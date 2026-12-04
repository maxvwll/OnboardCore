use crate::tray;
use hidapi::{BusType, HidApi};
use onboardcore_core::*;
use serde_json::{json, Value};
use std::{
    collections::BTreeMap,
    io::{self, Write},
    process::{Child, Command, Stdio},
    sync::{mpsc, Arc, Mutex},
    thread,
    time::{Duration, Instant},
};

type Samples = BTreeMap<String, (Instant, Option<BatteryState>)>;
type RadioCache = BTreeMap<String, (Instant, Option<Value>)>;
fn inventory(samples: &mut Samples, radio: &mut RadioCache) -> io::Result<BTreeMap<String, Value>> {
    let api = HidApi::new().map_err(io::Error::other)?;
    let mut rows = BTreeMap::<String, Value>::new();
    let registry = DriverRegistry::default();
    let mut seen = std::collections::BTreeSet::new();
    let mut generic = BTreeMap::<String, Value>::new();
    let mut claimed = std::collections::BTreeSet::new();
    for d in api.device_list() {
        let (container, level) = crate::pnp::metadata(&d.path().to_string_lossy());
        if crate::telemetry::candidate(d) {
            let path = d.path().to_string_lossy().into_owned();
            seen.insert(path.clone());
            if radio
                .get(&path)
                .is_none_or(|(last, _)| last.elapsed() >= Duration::from_secs(30))
            {
                radio.insert(
                    path.clone(),
                    (Instant::now(), crate::telemetry::probe(&api, d)),
                );
            }
            if let Some((_, Some(row))) = radio.get(&path) {
                let key = container.clone().unwrap_or(path);
                claimed.insert(key.clone());
                crate::units::insert(&mut rows, &key, row);
                continue;
            }
        }
        if crate::logitech::endpoint(d) {
            let key = d.path().to_string_lossy().into_owned();
            seen.insert(key.clone());
            if radio
                .get(&key)
                .is_none_or(|(last, _)| last.elapsed() >= Duration::from_secs(30))
            {
                radio.insert(
                    key.clone(),
                    (Instant::now(), crate::logitech::probe(&api, d)),
                );
            }
            if let Some((_, Some(row))) = radio.get(&key) {
                if let Some(id) = &container {
                    claimed.insert(id.clone());
                }
                crate::units::insert(&mut rows, &key, row);
            }
            continue;
        }
        let ep = Endpoint {
            path: d.path().to_string_lossy().into_owned(),
            serial: d.serial_number().map(str::to_owned),
            container_id: None,
            vid_pid: Some((d.vendor_id(), d.product_id())),
            usage: Some((d.usage_page(), d.usage())),
            os_class: None,
            product: d.product_string().map(str::to_owned),
            manufacturer: d.manufacturer_string().map(str::to_owned),
            connection: match d.bus_type() {
                BusType::Usb => ConnectionType::Usb,
                BusType::Bluetooth => ConnectionType::Bluetooth,
                _ => ConnectionType::Unknown,
            },
            ble_battery: None,
        };
        let snapshot = registry
            .resolve(&ep)
            .map_err(|e| io::Error::other(format!("{e:?}")))?
            .snapshot();
        let name = ep
            .product
            .as_deref()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or("Interface HID");
        let category = match snapshot.category {
            DeviceCategory::Keyboard => "Teclado",
            DeviceCategory::Controller => "Controle",
            DeviceCategory::Mouse => "Mouse",
            DeviceCategory::Other => "Outros",
        };
        let transport = match ep.connection {
            ConnectionType::Usb => "USB",
            ConnectionType::Bluetooth => "BT",
            ConnectionType::Radio24Ghz => "2.4GHz",
            ConnectionType::Unknown => "Desconhecido",
        };
        let ds4 = d.vendor_id() == 0x054c
            && matches!(d.product_id(), 0x05c4 | 0x09cc)
            && ep.usage == Some((1, 5))
            && matches!(
                ep.connection,
                ConnectionType::Usb | ConnectionType::Bluetooth
            );
        if !ds4 {
            let ctl472 = (d.vendor_id(), d.product_id()) == (1386, 890);
            let tablet = ctl472 || d.usage_page() == 0x0d && matches!(d.usage(), 1 | 2);
            if !tablet && category == "Outros" {
                continue;
            }
            if d.vendor_id() == 0x046d && d.product_id() == 0xc547 {
                continue;
            } // o receiver sozinho não confirma um mouse conectado
            let key = container.unwrap_or_else(|| ep.path.clone());
            let class = if tablet { "Mesa" } else { category };
            let row = json!({"name":name,"category":class,"online":true,"transport":transport,
                "deluxHub":d.vendor_id()==0x3554 && matches!(d.product_id(),0xfb25|0xfb26|0xfb23),"tablet":ctl472,"mouse":class=="Mouse","battery":level.is_some(),"level":level,"generic":true,
                "detail":format!("VID {:04X} · PID {:04X}",d.vendor_id(),d.product_id())});
            crate::units::merge_generic(&mut generic, key, row);
            continue;
        }
        if let Some(id) = &container {
            claimed.insert(id.clone());
        }
        let reading = if ds4 {
            let key = &ep.path;
            if samples
                .get(key)
                .is_none_or(|(last, _)| last.elapsed() >= Duration::from_secs(30))
            {
                let mut bytes = [0u8; 128];
                let sample = d
                    .open_device(&api)
                    .ok()
                    .and_then(|dev| dev.read_timeout(&mut bytes, 250).ok())
                    .and_then(|n| {
                        crate::ds4::decode(&bytes[..n], ep.connection == ConnectionType::Bluetooth)
                    });
                samples.insert(key.clone(), (Instant::now(), sample));
            }
            samples.get(key).and_then(|(_, value)| *value)
        } else {
            None
        };
        let detail = format!(
            "VID {:04X} · PID {:04X} · Usage {:04X}/{:04X}{}",
            d.vendor_id(),
            d.product_id(),
            d.usage_page(),
            d.usage(),
            if ds4 && reading.is_none() {
                " · DS4: aguardando report de bateria"
            } else if ds4 {
                " · DS4: nível aproximado"
            } else {
                ""
            }
        );
        rows.insert(ep.path.clone(), json!({"name":name,"category":category,"transport":transport,"online":true,
            "battery":true,"detail":detail,"padPath":ep.path,
            "modes":snapshot.capabilities.modes().iter().map(|m|m.label()).collect::<Vec<_>>(),
            "level":reading.and_then(|r|r.level).map(Percent::get),"charge":reading.map(|r|format!("{:?}",r.charge))}));
    }
    generic.retain(|id, _| !claimed.contains(id));
    rows.extend(generic);
    radio.retain(|key, _| seen.contains(key));
    samples.retain(|k, _| rows.contains_key(k));
    Ok(rows)
}

struct Panel {
    child: Child,
    latest: Arc<Mutex<String>>,
    changed: mpsc::SyncSender<()>,
}
impl Panel {
    fn open(mini: bool) -> io::Result<Self> {
        let path = std::env::current_exe()?.with_file_name("onboardcore-ui.exe");
        let mut child = Command::new(path)
            .arg(if mini { "--mini" } else { "--main" })
            .stdin(Stdio::piped())
            .spawn()?;
        let mut pipe = child.stdin.take().unwrap();
        let latest = Arc::new(Mutex::new(String::new()));
        let data = latest.clone();
        let (changed, rx) = mpsc::sync_channel(1);
        thread::spawn(move || {
            while rx.recv().is_ok() {
                let line = data.lock().unwrap().clone();
                if writeln!(pipe, "{line}").is_err() {
                    break;
                }
            }
        });
        Ok(Self {
            child,
            latest,
            changed,
        })
    }
    fn send(&self, frame: Value) {
        *self.latest.lock().unwrap() = frame.to_string();
        let _ = self.changed.try_send(());
    }
}
impl Drop for Panel {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

pub fn run() -> io::Result<()> {
    let (tx, rx) = mpsc::channel();
    let tray_thread = thread::spawn(move || tray::run(tx));
    let mut state = BTreeMap::<String, Value>::new();
    let mut error = None;
    let mut panel: Option<Panel> = None;
    let mut activation = 0u64;
    let mut mini = false;
    let mut samples = Samples::new();
    let mut radio = RadioCache::new();
    let mut audio = BTreeMap::new();
    let mut audio_due = Instant::now();
    loop {
        let event = if let Some(deadline) = samples
            .values()
            .map(|(last, _)| *last + Duration::from_secs(30))
            .chain(
                radio
                    .values()
                    .map(|(last, _)| *last + Duration::from_secs(30)),
            )
            .chain(Some(audio_due))
            .min()
        {
            match rx.recv_timeout(deadline.saturating_duration_since(Instant::now())) {
                Ok(e) => e,
                Err(mpsc::RecvTimeoutError::Timeout) => tray::Event::Refresh,
                Err(_) => break,
            }
        } else {
            match rx.recv() {
                Ok(e) => e,
                Err(_) => break,
            }
        };
        match event {
            tray::Event::Exit => break,
            tray::Event::Refresh => match inventory(&mut samples, &mut radio) {
                Ok(mut rows) => {
                    if Instant::now() >= audio_due {
                        audio = crate::headset::rows();
                        audio_due = Instant::now() + Duration::from_secs(30);
                    }
                    rows.extend(audio.clone());
                    let mut lines = vec![String::from("OnboardCore")];
                    for row in rows.values() {
                        if let (Some(name), Some(n)) = (row["name"].as_str(), row["level"].as_u64())
                        {
                            lines.push(format!("{name} · {n}%"));
                        }
                    }
                    tray::update_tip(lines.join("\n"));
                    for row in state.values_mut() {
                        row["online"] = json!(false);
                    }
                    for (key, mut row) in rows {
                        row["id"] = json!(key);
                        state.insert(key, row);
                    }
                    // O histórico expira ao fechar o daemon; limita entradas offline.
                    let excess = state
                        .values()
                        .filter(|v| v["online"] == false)
                        .count()
                        .saturating_sub(128);
                    let expired = state
                        .iter()
                        .filter(|(_, v)| v["online"] == false)
                        .take(excess)
                        .map(|(k, _)| k.clone())
                        .collect::<Vec<_>>();
                    for key in expired {
                        state.remove(&key);
                    }
                    error = None;
                }
                Err(e) => {
                    audio_due = Instant::now() + Duration::from_secs(30);
                    for (last, _) in radio.values_mut() {
                        *last = Instant::now();
                    }
                    for (last, _) in samples.values_mut() {
                        *last = Instant::now();
                    }
                    error = Some(format!(
                        "Inventário indisponível. Última leitura preservada. {e}"
                    ))
                }
            },
            tray::Event::Open(compact) => {
                activation += 1;
                mini = compact;
                if panel
                    .as_mut()
                    .and_then(|p| p.child.try_wait().ok())
                    .flatten()
                    .is_some()
                {
                    panel = None;
                }
                if panel.is_none() {
                    match Panel::open(mini) {
                        Ok(p) => panel = Some(p),
                        Err(e) => tray::message(&format!("Falha ao abrir onboardcore-ui.exe. {e}")),
                    }
                }
            }
        }
        if let Some(ref p) = panel {
            p.send(json!({"version":1,"activation":activation,"mini":mini,"error":error,"devices":state.values().collect::<Vec<_>>()}));
        }
    }
    drop(panel);
    tray_thread
        .join()
        .map_err(|_| io::Error::other("Falha na thread da tray"))?
}
