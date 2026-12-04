//! A thread da janela Win32 só encaminha eventos. A enumeração roda em outra thread.
use std::os::windows::io::{FromRawHandle, OwnedHandle};
use std::{cell::Cell, io, mem::size_of, ptr::null_mut, sync::mpsc::Sender};
use windows_sys::{
    core::w,
    Win32::{
        Devices::HumanInterfaceDevice::GUID_DEVINTERFACE_HID,
        Foundation::*,
        System::{LibraryLoader::GetModuleHandleW, Threading::CreateMutexW},
        UI::{Shell::*, WindowsAndMessaging::*},
    },
};

pub enum Event {
    Refresh,
    Open(bool),
    Exit,
}
const TRAY_EVENT: u32 = WM_APP + 1;
const OPEN_MAIN: u32 = WM_APP + 2;
thread_local! {
    static EVENTS: std::cell::OnceCell<Sender<Event>> = const { std::cell::OnceCell::new() };
    static RESTART: Cell<u32> = const { Cell::new(0) };
    static ICON: Cell<HICON> = const { Cell::new(std::ptr::null_mut()) };
}
fn send(e: Event) {
    EVENTS.with(|slot| {
        if let Some(tx) = slot.get() {
            let _ = tx.send(e);
        }
    });
}
pub fn message(text: &str) {
    let wide = text.encode_utf16().chain(Some(0)).collect::<Vec<_>>();
    unsafe {
        MessageBoxW(
            null_mut(),
            wide.as_ptr(),
            w!("OnboardCore"),
            MB_OK | MB_ICONINFORMATION,
        );
    }
}
static TIP: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());
pub fn update_tip(text: String) {
    let mut tip = TIP.lock().unwrap();
    if *tip == text {
        return;
    }
    *tip = text;
    unsafe {
        let hwnd = FindWindowW(w!("OnboardCore.InventoryWindow.v1"), std::ptr::null());
        if !hwnd.is_null() {
            PostMessageW(hwnd, WM_APP + 3, 0, 0);
        }
    }
}
unsafe fn icon_data(hwnd: HWND) -> NOTIFYICONDATAW {
    let mut n = NOTIFYICONDATAW {
        cbSize: size_of::<NOTIFYICONDATAW>() as u32,
        hWnd: hwnd,
        uID: 1,
        uFlags: NIF_MESSAGE | NIF_ICON | NIF_TIP,
        uCallbackMessage: TRAY_EVENT,
        hIcon: ICON.get(),
        ..Default::default()
    };
    let tip = TIP.lock().unwrap();
    let text = if tip.is_empty() {
        "OnboardCore"
    } else {
        tip.as_str()
    };
    for (slot, c) in n.szTip.iter_mut().take(127).zip(text.encode_utf16()) {
        *slot = c;
    }
    n
}
unsafe fn menu(hwnd: HWND) {
    let menu = CreatePopupMenu();
    if menu.is_null() {
        return;
    }
    AppendMenuW(menu, MF_STRING, 1, w!("Abrir inventário"));
    AppendMenuW(menu, MF_STRING, 2, w!("Encerrar OnboardCore"));
    let mut cursor = POINT::default();
    GetCursorPos(&mut cursor);
    SetForegroundWindow(hwnd);
    let selected = TrackPopupMenu(
        menu,
        TPM_RETURNCMD | TPM_RIGHTBUTTON,
        cursor.x,
        cursor.y,
        0,
        hwnd,
        null_mut(),
    );
    DestroyMenu(menu);
    match selected {
        1 => send(Event::Open(false)),
        2 => {
            PostMessageW(hwnd, WM_CLOSE, 0, 0);
        }
        _ => {}
    }
}
unsafe extern "system" fn window_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        id if id == WM_APP + 4 => crate::remap::config(wparam, lparam == 1),
        id if id == WM_APP + 3 => {
            Shell_NotifyIconW(NIM_MODIFY, &icon_data(hwnd));
            0
        }
        TRAY_EVENT => {
            match lparam as u32 {
                WM_LBUTTONUP => send(Event::Open(true)),
                WM_RBUTTONUP | WM_CONTEXTMENU => menu(hwnd),
                _ => {}
            }
            0
        }
        OPEN_MAIN => {
            send(Event::Open(false));
            0
        }
        WM_DEVICECHANGE
            if matches!(
                wparam as u32,
                DBT_DEVICEARRIVAL | DBT_DEVICEREMOVECOMPLETE | DBT_DEVNODES_CHANGED
            ) =>
        {
            // Reprogramar o mesmo timer agrega eventos de um dispositivo composto.
            SetTimer(hwnd, 1, 200, None);
            1
        }
        WM_TIMER if wparam == 1 => {
            KillTimer(hwnd, 1);
            send(Event::Refresh);
            0
        }
        WM_POWERBROADCAST if wparam as u32 == PBT_APMRESUMEAUTOMATIC => {
            send(Event::Refresh);
            1
        }
        WM_CLOSE => {
            DestroyWindow(hwnd);
            0
        }
        WM_DESTROY => {
            Shell_NotifyIconW(NIM_DELETE, &icon_data(hwnd));
            PostQuitMessage(0);
            0
        }
        id if id != 0 && id == RESTART.get() => {
            Shell_NotifyIconW(NIM_ADD, &icon_data(hwnd));
            0
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

pub fn run(tx: Sender<Event>) -> io::Result<()> {
    // Ponteiros e recursos abaixo pertencem a esta thread até a saída do message loop.
    unsafe {
        let class = w!("OnboardCore.InventoryWindow.v1");
        let handle = CreateMutexW(null_mut(), 0, w!("Local\\OnboardCore.Inventory.v1"));
        if handle.is_null() {
            return Err(io::Error::last_os_error());
        }
        let already_running = GetLastError() == ERROR_ALREADY_EXISTS;
        let _single_instance = OwnedHandle::from_raw_handle(handle);
        if already_running {
            let previous = FindWindowW(class, null_mut());
            if !previous.is_null() {
                PostMessageW(previous, OPEN_MAIN, 0, 0);
            }
            return Ok(());
        }
        let instance = GetModuleHandleW(null_mut());
        let wc = WNDCLASSW {
            hInstance: instance,
            lpfnWndProc: Some(window_proc),
            lpszClassName: class,
            ..Default::default()
        };
        EVENTS.with(|slot| {
            let _ = slot.set(tx);
        });
        if RegisterClassW(&wc) == 0 {
            return Err(io::Error::last_os_error());
        }
        let hwnd = CreateWindowExW(
            0,
            class,
            w!("OnboardCore"),
            0,
            0,
            0,
            0,
            0,
            null_mut(),
            null_mut(),
            instance,
            null_mut(),
        );
        if hwnd.is_null() {
            return Err(io::Error::last_os_error());
        }
        let ico = include_bytes!("../../../assets/tray.ico");
        // ICO de uma única imagem DIB. Cabeçalho ICONDIR + uma entrada ICONDIRENTRY.
        let dib = &ico[22..];
        let icon =
            CreateIconFromResourceEx(dib.as_ptr(), dib.len() as u32, 1, 0x00030000, 16, 16, 0);
        if icon.is_null() {
            return Err(io::Error::last_os_error());
        }
        ICON.set(icon);
        RESTART.set(RegisterWindowMessageW(w!("TaskbarCreated")));
        if Shell_NotifyIconW(NIM_ADD, &icon_data(hwnd)) == 0 {
            return Err(io::Error::other("Falha ao criar o ícone da tray"));
        }
        let filter = DEV_BROADCAST_DEVICEINTERFACE_W {
            dbcc_size: size_of::<DEV_BROADCAST_DEVICEINTERFACE_W>() as u32,
            dbcc_devicetype: DBT_DEVTYP_DEVICEINTERFACE,
            dbcc_classguid: GUID_DEVINTERFACE_HID,
            ..Default::default()
        };
        let notify = RegisterDeviceNotificationW(
            hwnd,
            (&filter as *const DEV_BROADCAST_DEVICEINTERFACE_W).cast(),
            DEVICE_NOTIFY_WINDOW_HANDLE,
        );
        if notify.is_null() {
            let e = io::Error::last_os_error();
            DestroyWindow(hwnd);
            DestroyIcon(icon);
            return Err(e);
        }
        send(Event::Refresh);
        send(Event::Open(false));
        let mut msg = MSG::default();
        let result = loop {
            match GetMessageW(&mut msg, null_mut(), 0, 0) {
                -1 => break Err(io::Error::last_os_error()),
                0 => break Ok(()),
                _ => {
                    TranslateMessage(&msg);
                    DispatchMessageW(&msg);
                }
            }
        };
        UnregisterDeviceNotification(notify);
        DestroyIcon(icon);
        send(Event::Exit);
        result
    }
}
