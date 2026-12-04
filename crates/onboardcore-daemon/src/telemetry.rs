//! Consultas limitadas aos identificadores e layouts documentados pelos respectivos drivers.
use hidapi::{DeviceInfo, HidApi, HidDevice};
use serde_json::{json, Value};
use std::{
    os::windows::io::{FromRawHandle, OwnedHandle},
    time::{Duration, Instant},
};
use windows_sys::Win32::{Devices::HumanInterfaceDevice::*, Foundation::*, Storage::FileSystem::*};

pub fn candidate(d: &DeviceInfo) -> bool {
    !matches!((d.usage_page(), d.usage()), (1, 2 | 6 | 7))
        && matches!(
            (d.vendor_id(), d.product_id()),
            (0x3554, 0xfb25 | 0xfb26 | 0xfb23) | (0x1532, 0x00c0 | 0x00c1)
        )
}
fn layout(d: &DeviceInfo) -> Option<HIDP_CAPS> {
    let path: Vec<u16> = d
        .path()
        .to_string_lossy()
        .encode_utf16()
        .chain(Some(0))
        .collect();
    unsafe {
        let h = CreateFileW(
            path.as_ptr(),
            0,
            FILE_SHARE_READ | FILE_SHARE_WRITE,
            std::ptr::null(),
            OPEN_EXISTING,
            0,
            std::ptr::null_mut(),
        );
        if h == INVALID_HANDLE_VALUE {
            return None;
        }
        let _handle = OwnedHandle::from_raw_handle(h);
        let mut data = 0;
        if !HidD_GetPreparsedData(h, &mut data) {
            return None;
        }
        let mut caps = HIDP_CAPS::default();
        let rc = HidP_GetCaps(data, &mut caps);
        HidD_FreePreparsedData(data);
        (rc == HIDP_STATUS_SUCCESS).then_some(caps)
    }
}
fn delux_query(dev: &HidDevice, cmd: u8) -> Option<[u8; 17]> {
    let mut out = [0u8; 17];
    out[0] = 8;
    out[1] = cmd;
    out[16] = 0x55u8.wrapping_sub(8 + cmd);
    if dev.write(&out).ok()? != out.len() {
        return None;
    }
    let end = Instant::now() + Duration::from_millis(220);
    while Instant::now() < end {
        let mut report = [0u8; 17];
        let n = dev
            .read_timeout(
                &mut report,
                end.saturating_duration_since(Instant::now()).as_millis() as i32,
            )
            .ok()?;
        if n == 17
            && report[..3] == [8, cmd, 0]
            && report.iter().fold(0u8, |a, b| a.wrapping_add(*b)) == 0x55
        {
            return Some(report);
        }
    }
    None
}
fn razer_exchange(dev: &HidDevice, class: u8, cmd: u8, args: &[u8]) -> Option<[u8; 91]> {
    let mut req = [0u8; 91];
    req[2] = 0x1f;
    req[6] = args.len() as u8;
    req[7] = class;
    req[9..9 + args.len()].copy_from_slice(args);
    req[8] = cmd;
    req[89] = req[3..89].iter().fold(0, |a, b| a ^ b);
    dev.send_feature_report(&req).ok()?;
    std::thread::sleep(Duration::from_millis(15));
    let mut ans = [0; 91];
    if dev.get_feature_report(&mut ans).ok()? == 91
        && ans[1] == 2
        && ans[2..9] == req[2..9]
        && ans[89] == ans[3..89].iter().fold(0, |a, b| a ^ b)
    {
        Some(ans)
    } else {
        None
    }
}
fn serial(dev: &HidDevice) -> Option<String> {
    let rsp = razer_exchange(dev, 0, 0x82, &[0; 22])?;
    let data = &rsp[9..31];
    let end = data.iter().position(|v| *v == 0).unwrap_or(data.len());
    let id = std::str::from_utf8(&data[..end]).ok()?.trim();
    (id.len() >= 5 && id.bytes().all(|b| b.is_ascii_graphic()) && !id.bytes().all(|b| b == b'0'))
        .then(|| id.to_owned())
}
fn axes(dev: &HidDevice) -> Option<[u16; 2]> {
    let r = razer_exchange(dev, 4, 0x85, &[0; 7])?;
    let xy = [
        u16::from_be_bytes([r[10], r[11]]),
        u16::from_be_bytes([r[12], r[13]]),
    ];
    xy.iter().all(|v| *v >= 100 && *v <= 35000).then_some(xy)
}
const DPI: &[u16] = &[
    100, 200, 400, 600, 800, 1000, 1200, 1600, 2000, 2400, 3200, 4800, 6400,
];
pub fn edit(req: Value) -> Result<Value, String> {
    let api = HidApi::new().map_err(|e| e.to_string())?;
    let d = api
        .device_list()
        .find(|d| {
            d.vendor_id() == 0x1532
                && candidate(d)
                && Some(d.path().to_string_lossy().as_ref()) == req["path"].as_str()
        })
        .ok_or("Mouse desconectado.")?;
    if layout(d).is_none_or(|c| c.FeatureReportByteLength != 91) {
        return Err("Coleção incompatível.".into());
    }
    let dev = d.open_device(&api).map_err(|e| e.to_string())?;
    let unit = serial(&dev).ok_or("Sem resposta de identidade.")?;
    if req["unit"] != unit {
        return Err("O mouse conectado mudou.".into());
    }
    let old = axes(&dev).ok_or("Falha ao ler o DPI atual.")?;
    let token = json!([unit, old]);
    if req["change"].is_null() {
        return Ok(
            json!({"token":token,"dpi":old,"allowed":DPI,"axes":true,"rates":[],"buttons":[]}),
        );
    }
    if req["token"] != token {
        return Err("O DPI mudou. Reabra o editor.".into());
    }
    let change = &req["change"];
    let axis = change["index"]
        .as_u64()
        .filter(|v| *v < 2)
        .ok_or("Eixo inválido.")? as usize;
    let v = change["value"]
        .as_u64()
        .and_then(|n| u16::try_from(n).ok())
        .filter(|n| DPI.contains(n))
        .ok_or("DPI inválido.")?;
    if change["kind"] != "dpi" {
        return Err("Ajuste inválido.".into());
    }
    let mut next = old;
    next[axis] = v;
    let [xh, xl] = next[0].to_be_bytes();
    let [yh, yl] = next[1].to_be_bytes();
    razer_exchange(&dev, 4, 5, &[1, xh, xl, yh, yl, 0, 0])
        .ok_or("O mouse não confirmou o comando de DPI.")?;
    if axes(&dev) != Some(next) {
        return Err("A releitura não confirmou o DPI.".into());
    }
    Ok(json!(true))
}
pub fn probe(api: &HidApi, d: &DeviceInfo) -> Option<Value> {
    let caps = layout(d)?;
    let mut editor = Value::Null;
    let mut unit_key = None;
    let (level, charge, radio) = if d.vendor_id() == 0x3554 {
        if caps.InputReportByteLength != 17 || caps.OutputReportByteLength != 17 {
            return None;
        }
        let dev = d.open_device(api).ok()?;
        if delux_query(&dev, 3)?[6] != 1 {
            return None;
        }
        let status = delux_query(&dev, 4)?;
        if status[6] > 100 || status[7] > 1 {
            return None;
        }
        (
            status[6],
            if status[7] == 1 {
                "Charging"
            } else {
                "Unknown"
            },
            d.product_id() != 0xfb25,
        )
    } else {
        if caps.FeatureReportByteLength != 91 {
            return None;
        }
        let dev = d.open_device(api).ok()?;
        let raw = razer_exchange(&dev, 7, 0x80, &[0; 2])?[10];
        if let Some(unit) = serial(&dev) {
            unit_key = Some(format!("viper-v3:{unit}"));
            if axes(&dev).is_some() {
                editor = json!({"driver":"razer","path":d.path().to_string_lossy(),"unit":unit});
            }
        }
        let charge = match razer_exchange(&dev, 7, 0x84, &[0; 2]).map(|r| r[10]) {
            Some(1) => "Charging",
            _ => "Unknown",
        };
        (
            ((u16::from(raw) * 100 + 127) / 255) as u8,
            charge,
            d.product_id() == 0x00c1,
        )
    };
    Some(
        json!({"name":d.product_string().unwrap_or("Mouse"),"category":"Mouse","transport":if radio{"2.4GHz"}else{"USB"},"online":true,"battery":true,"mouse":true,"deluxHub":d.vendor_id()==0x3554,"unitKey":unit_key,"editor":editor,"level":level,"charge":charge,"detail":format!("VID {:04X} · PID {:04X}",d.vendor_id(),d.product_id())}),
    )
}
