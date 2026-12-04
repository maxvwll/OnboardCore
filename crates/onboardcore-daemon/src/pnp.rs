//! Lê metadados PnP sem abrir a coleção HID de entrada.
use windows_sys::Win32::Foundation::DEVPROPKEY;
use windows_sys::{
    core::GUID,
    Win32::Devices::{DeviceAndDriverInstallation::*, Properties::*},
};
pub fn metadata(path: &str) -> (Option<String>, Option<u8>) {
    let path: Vec<u16> = path.encode_utf16().chain(Some(0)).collect();
    unsafe {
        let mut instance = [0u16; 512];
        let mut len = (instance.len() * 2) as u32;
        let mut ty = 0;
        if CM_Get_Device_Interface_PropertyW(
            path.as_ptr(),
            &DEVPKEY_Device_InstanceId,
            &mut ty,
            instance.as_mut_ptr().cast(),
            &mut len,
            0,
        ) != CR_SUCCESS
        {
            return (None, None);
        }
        let mut node = 0;
        if CM_Locate_DevNodeW(&mut node, instance.as_ptr(), 0) != CR_SUCCESS {
            return (None, None);
        }
        let mut id = [0u8; 16];
        len = 16;
        let container = (CM_Get_DevNode_PropertyW(
            node,
            &DEVPKEY_Device_ContainerId,
            &mut ty,
            id.as_mut_ptr(),
            &mut len,
            0,
        ) == CR_SUCCESS
            && ty == DEVPROP_TYPE_GUID
            && id != [0; 16]
            && id
                != [
                    0, 0, 0, 0, 0, 0, 0, 0, 255, 255, 255, 255, 255, 255, 255, 255,
                ])
        .then(|| format!("pnp:{id:02x?}"));
        let prop = DEVPROPKEY {
            fmtid: GUID::from_u128(0x104ea319_6ee2_4701_bd47_8ddbf425bbe5),
            pid: 2,
        };
        let mut level = 0;
        len = 1;
        let level = (CM_Get_DevNode_PropertyW(node, &prop, &mut ty, &mut level, &mut len, 0)
            == CR_SUCCESS
            && ty == DEVPROP_TYPE_BYTE
            && level <= 100)
            .then_some(level);
        (container, level)
    }
}
