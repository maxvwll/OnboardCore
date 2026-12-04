//! Somente dispositivos Bluetooth Classic de áudio com conexão ativa e nível no PnP.
use serde_json::{json, Value};
use std::{
    collections::BTreeMap,
    mem::size_of,
    ptr::{null, null_mut},
};
use windows_sys::{
    core::GUID,
    Win32::{
        Devices::{Bluetooth::*, DeviceAndDriverInstallation::*, Properties::*},
        Foundation::*,
    },
};
pub fn rows() -> BTreeMap<String, Value> {
    let mut result = BTreeMap::new();
    unsafe {
        let query = BLUETOOTH_DEVICE_SEARCH_PARAMS {
            dwSize: size_of::<BLUETOOTH_DEVICE_SEARCH_PARAMS>() as u32,
            fReturnConnected: 1,
            ..Default::default()
        };
        let mut dev = BLUETOOTH_DEVICE_INFO {
            dwSize: size_of::<BLUETOOTH_DEVICE_INFO>() as u32,
            ..Default::default()
        };
        let find = BluetoothFindFirstDevice(&query, &mut dev);
        if find.is_null() {
            return result;
        }
        let mut audio = BTreeMap::new();
        loop {
            if dev.fConnected != 0 && (dev.ulClassofDevice >> 8) & 31 == 4 {
                let addr = format!("{:012X}", dev.Address.Anonymous.ullLong);
                let n = dev
                    .szName
                    .iter()
                    .position(|x| *x == 0)
                    .unwrap_or(dev.szName.len());
                audio.insert(
                    format!("BTHENUM\\DEV_{addr}"),
                    String::from_utf16_lossy(&dev.szName[..n]),
                );
            }
            if BluetoothFindNextDevice(find, &mut dev) == 0 {
                break;
            }
        }
        BluetoothFindDeviceClose(find);
        if audio.is_empty() {
            return result;
        }
        let class = GUID::from_u128(0xe0cbf06c_cd8b_4647_bB8a_263b43f0f974);
        let set = SetupDiGetClassDevsW(&class, null(), null_mut(), DIGCF_PRESENT);
        if set == INVALID_HANDLE_VALUE as isize {
            return result;
        }
        let prop = DEVPROPKEY {
            fmtid: GUID::from_u128(0x104ea319_6ee2_4701_bd47_8ddbf425bbe5),
            pid: 2,
        };
        let mut info = SP_DEVINFO_DATA {
            cbSize: size_of::<SP_DEVINFO_DATA>() as u32,
            ..Default::default()
        };
        for i in 0.. {
            if SetupDiEnumDeviceInfo(set, i, &mut info) == 0 {
                break;
            }
            let mut id = [0u16; 512];
            if SetupDiGetDeviceInstanceIdW(set, &info, id.as_mut_ptr(), 512, null_mut()) == 0 {
                continue;
            }
            let id =
                String::from_utf16_lossy(&id[..id.iter().position(|x| *x == 0).unwrap_or(512)])
                    .to_ascii_uppercase();
            let Some((prefix, _)) = id.rsplit_once('\\') else {
                continue;
            };
            let Some(name) = audio.get(prefix) else {
                continue;
            };
            let mut level = 0u8;
            let mut ty = 0;
            if SetupDiGetDevicePropertyW(set, &info, &prop, &mut ty, &mut level, 1, null_mut(), 0)
                != 0
                && ty == DEVPROP_TYPE_BYTE
                && level <= 100
            {
                result.insert(prefix.into(),json!({"name":name,"battery":true,"level":level,"charge":null,"category":"Áudio","transport":"BT","online":true,"detail":"Bateria informada pelo Windows","modes":["READ_ONLY"]}));
            }
        }
        SetupDiDestroyDeviceInfoList(set);
    }
    result
}
