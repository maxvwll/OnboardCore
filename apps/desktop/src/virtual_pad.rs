use hidapi::{BusType, HidApi};
use serde_json::{json, Value};
use std::{
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc, Mutex,
    },
    time::{Duration, Instant},
};
use vigem_client::{Client, TargetId, XButtons, XGamepad, Xbox360Wired};
#[derive(Default)]
pub struct Session {
    inner: Mutex<Inner>,
}
#[derive(Default)]
struct Inner {
    path: Option<String>,
    stop: Option<Arc<AtomicBool>>,
    message: String,
}
impl Session {
    pub fn status(&self) -> Value {
        let v = self.inner.lock().unwrap();
        json!({"path":v.path,"message":v.message})
    }
    pub fn toggle(self: &Arc<Self>, path: String, start: bool) -> Result<(), String> {
        let mut v = self.inner.lock().map_err(|_| "Sessão indisponível")?;
        if !start {
            if let Some(s) = &v.stop {
                s.store(true, Ordering::Release);
            }
            return Ok(());
        }
        if v.stop.is_some() {
            return Err("Já existe uma sessão Xbox em andamento.".into());
        }
        let stop = Arc::new(AtomicBool::new(false));
        v.path = Some(path.clone());
        v.stop = Some(stop.clone());
        v.message = "Conectando o controle virtual…".into();
        let this = self.clone();
        std::thread::spawn(move || {
            let result = stream(&path, &stop, || {
                this.inner.lock().unwrap().message =
                    "Xbox 360 ativo. Mantenha o painel aberto enquanto joga.".into()
            });
            let mut v = this.inner.lock().unwrap();
            v.stop = None;
            v.path = None;
            v.message = result
                .err()
                .unwrap_or_else(|| "Modo Xbox encerrado.".into());
        });
        Ok(())
    }
}
fn stream(path: &str, stop: &AtomicBool, ready: impl FnOnce()) -> Result<(), String> {
    let api = HidApi::new().map_err(|e| e.to_string())?;
    let d = api
        .device_list()
        .find(|d| {
            d.path().to_string_lossy() == path
                && d.vendor_id() == 0x054c
                && matches!(d.product_id(), 0x05c4 | 0x09cc)
                && (d.usage_page(), d.usage()) == (1, 5)
        })
        .ok_or("Reconecte o DualShock 4.")?;
    let bt = matches!(d.bus_type(), BusType::Bluetooth);
    let dev = d.open_device(&api).map_err(|e| e.to_string())?;
    let client = Client::connect()
        .map_err(|_| "Instale Extras/ViGEmBus_1.22.0.exe uma vez e tente novamente.")?;
    let mut target = Xbox360Wired::new(client, TargetId::XBOX360_WIRED);
    target
        .plugin()
        .and_then(|_| target.wait_ready())
        .map_err(|e| e.to_string())?;
    let mut ready = Some(ready);
    let mut buf = [0; 128];
    let mut last = Instant::now();
    while !stop.load(Ordering::Acquire) {
        let n = dev
            .read_timeout(&mut buf, 100)
            .map_err(|_| "Controle desconectado.")?;
        if let Some(v) = crate::padmap::decode(&buf[..n], bt) {
            let [lx, ly, rx, ry] = v.axes;
            target
                .update(&XGamepad {
                    buttons: XButtons(v.buttons),
                    left_trigger: v.triggers[0],
                    right_trigger: v.triggers[1],
                    thumb_lx: lx,
                    thumb_ly: ly,
                    thumb_rx: rx,
                    thumb_ry: ry,
                })
                .map_err(|e| e.to_string())?;
            last = Instant::now();
            if let Some(f) = ready.take() {
                f()
            }
        } else if last.elapsed() > Duration::from_secs(3) {
            return Err("Sem input report compatível. Teste com um cabo USB de dados.".into());
        }
    }
    Ok(())
}
