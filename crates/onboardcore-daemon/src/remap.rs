//! Cliques laterais globais. A thread Win32 da tray mantém a sessão.
use std::{cell::Cell, ptr::null_mut};
use windows_sys::Win32::{
    System::LibraryLoader::GetModuleHandleW,
    UI::{Input::KeyboardAndMouse::*, WindowsAndMessaging::*},
};
thread_local! {
    static MAP:Cell<u8>=const{Cell::new(0)};
    static PENDING:Cell<[u8;2]>=const{Cell::new([0;2])};
    static HOOK:Cell<HHOOK>=const{Cell::new(null_mut())};
}
pub fn config(packed: usize, set: bool) -> isize {
    if !set {
        return MAP.get().into();
    }
    if packed > 15 {
        return -1;
    }
    if packed != 0 && HOOK.get().is_null() {
        let hook = unsafe {
            SetWindowsHookExW(
                WH_MOUSE_LL,
                Some(callback),
                GetModuleHandleW(std::ptr::null()),
                0,
            )
        };
        if hook.is_null() {
            return -1;
        }
        HOOK.set(hook);
    }
    MAP.set(packed as u8);
    if packed == 0 && !HOOK.get().is_null() && PENDING.get() == [0, 0] {
        unsafe {
            UnhookWindowsHookEx(HOOK.get());
        }
        HOOK.set(null_mut());
    }
    packed as isize
}
unsafe extern "system" fn callback(code: i32, msg: usize, info: isize) -> isize {
    if code == HC_ACTION as i32 && matches!(msg as u32, WM_XBUTTONDOWN | WM_XBUTTONUP) {
        let data = &*(info as *const MSLLHOOKSTRUCT);
        let id = (data.mouseData >> 16) as usize;
        if data.flags & LLMHF_INJECTED == 0 && (1..=2).contains(&id) {
            let i = id - 1;
            let mut held = PENDING.get();
            if msg as u32 == WM_XBUTTONDOWN {
                held[i] = (MAP.get() >> (2 * i)) & 3;
                PENDING.set(held);
                if held[i] != 0 {
                    return 1;
                }
            } else if held[i] != 0 {
                let dest = held[i];
                held[i] = 0;
                PENDING.set(held);
                let (down, up, extra) = match dest {
                    1 => (MOUSEEVENTF_MIDDLEDOWN, MOUSEEVENTF_MIDDLEUP, 0),
                    2 => (MOUSEEVENTF_XDOWN, MOUSEEVENTF_XUP, 1),
                    _ => (MOUSEEVENTF_XDOWN, MOUSEEVENTF_XUP, 2),
                };
                let events = [down, up].map(|flags| INPUT {
                    r#type: INPUT_MOUSE,
                    Anonymous: INPUT_0 {
                        mi: MOUSEINPUT {
                            dwFlags: flags,
                            mouseData: extra,
                            ..Default::default()
                        },
                    },
                });
                SendInput(2, events.as_ptr(), std::mem::size_of::<INPUT>() as i32);
                if held == [0, 0] && MAP.get() == 0 {
                    config(0, true);
                }
                return 1;
            }
        }
    }
    CallNextHookEx(null_mut(), code, msg, info)
}
