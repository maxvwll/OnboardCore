//! Core Audio, apenas endpoints de reprodução ativos. Consultado quando o editor abre.
use serde_json::{json, Value};
use windows::{
    core::{Result, PWSTR},
    Win32::{
        Devices::FunctionDiscovery::PKEY_Device_FriendlyName,
        Media::Audio::{Endpoints::IAudioEndpointVolume, *},
        System::Com::{StructuredStorage::*, *},
    },
};
unsafe fn take_text(p: PWSTR) -> String {
    let s = p.to_string().unwrap_or_default();
    CoTaskMemFree(Some(p.0.cast()));
    s
}
unsafe fn inventory(id: Option<String>, level: Option<u8>, mute: Option<bool>) -> Result<Value> {
    let mgr: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
    let list = mgr.EnumAudioEndpoints(eRender, DEVICE_STATE_ACTIVE)?;
    let mut items = Vec::new();
    let mut changed = false;
    for n in 0..list.GetCount()? {
        let d = list.Item(n)?;
        let key = take_text(d.GetId()?);
        let Ok(control) = d.Activate::<IAudioEndpointVolume>(CLSCTX_ALL, None) else {
            continue;
        };
        if Some(&key) == id.as_ref() {
            if let Some(v) = level {
                control.SetMasterVolumeLevelScalar(f32::from(v) / 100., std::ptr::null())?
            }
            if let Some(v) = mute {
                control.SetMute(v, std::ptr::null())?
            }
            changed = true;
        }
        let name = d
            .OpenPropertyStore(STGM_READ)
            .and_then(|store| store.GetValue(&PKEY_Device_FriendlyName))
            .ok()
            .and_then(|mut value| {
                let s = PropVariantToStringAlloc(&value).ok().map(|p| take_text(p));
                let _ = PropVariantClear(&mut value);
                s
            })
            .unwrap_or_else(|| format!("Saída {}", n + 1));
        if let (Ok(vol), Ok(muted)) = (control.GetMasterVolumeLevelScalar(), control.GetMute()) {
            items.push(json!({"id":key,"name":name,"level":(vol*100.).round() as u8,"mute":muted.as_bool()}));
        }
    }
    if id.is_some() && !changed {
        return Err(windows::core::Error::new(
            windows::Win32::Foundation::E_FAIL,
            "Saída desconectada.",
        ));
    }
    Ok(json!(items))
}
pub fn edit(
    id: Option<String>,
    level: Option<u8>,
    mute: Option<bool>,
) -> std::result::Result<Value, String> {
    if level.is_some_and(|v| v > 100) {
        return Err("Volume inválido.".into());
    }
    unsafe {
        CoInitializeEx(None, COINIT_MULTITHREADED)
            .ok()
            .map_err(|e| e.to_string())?;
        let value = inventory(id, level, mute);
        CoUninitialize();
        value.map_err(|e| e.to_string())
    }
}
