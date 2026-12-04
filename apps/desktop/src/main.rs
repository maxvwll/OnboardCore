#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]
#[cfg(windows)]
mod audio;
#[cfg(any(windows, test))]
mod padmap;
#[cfg(windows)]
mod tablet;
#[cfg(windows)]
mod virtual_pad;
#[cfg(windows)]
mod desktop {
    use crate::virtual_pad::Session;
    use std::sync::Arc;
    #[tauri::command]
    fn pad_status(state: tauri::State<'_, Arc<Session>>) -> Value {
        state.status()
    }
    #[tauri::command]
    fn pad_toggle(
        state: tauri::State<'_, Arc<Session>>,
        path: String,
        start: bool,
    ) -> Result<(), String> {
        state.inner().toggle(path, start)
    }
    #[tauri::command]
    fn open_delux_hub() -> Result<(), String> {
        use windows_sys::{
            core::w,
            Win32::UI::{Shell::ShellExecuteW, WindowsAndMessaging::SW_SHOWNORMAL},
        };
        let result = unsafe {
            ShellExecuteW(
                std::ptr::null_mut(),
                w!("open"),
                w!("microsoft-edge:https://www.controlhub.top/delux/"),
                std::ptr::null(),
                std::ptr::null(),
                SW_SHOWNORMAL,
            )
        };
        if result as isize <= 32 {
            return Err(
                "Abra https://www.controlhub.top/delux/ no Edge para usar o configurador.".into(),
            );
        }
        Ok(())
    }
    #[tauri::command]
    async fn audio_outputs(
        id: Option<String>,
        level: Option<u8>,
        mute: Option<bool>,
    ) -> Result<Value, String> {
        tauri::async_runtime::spawn_blocking(move || crate::audio::edit(id, level, mute))
            .await
            .map_err(|e| e.to_string())?
    }
    #[tauri::command]
    fn side_buttons(mapping: Option<u8>) -> Result<usize, String> {
        use windows_sys::{core::w, Win32::UI::WindowsAndMessaging::*};
        if mapping.is_some_and(|v| v > 15) {
            return Err("Mapeamento inválido.".into());
        }
        unsafe {
            let hwnd = FindWindowW(w!("OnboardCore.InventoryWindow.v1"), std::ptr::null());
            let mut result = 0usize;
            if hwnd.is_null()
                || SendMessageTimeoutW(
                    hwnd,
                    WM_APP + 4,
                    mapping.unwrap_or(0) as usize,
                    mapping.is_some() as isize,
                    SMTO_ABORTIFHUNG,
                    1000,
                    &mut result,
                ) == 0
                || result > 15
            {
                return Err("O daemon não confirmou a atribuição.".into());
            }
            Ok(result)
        }
    }
    #[tauri::command]
    fn pointer_speed(speed: Option<u32>) -> Result<u32, String> {
        use windows_sys::Win32::UI::WindowsAndMessaging::*;
        let mut value = 0u32;
        unsafe {
            if let Some(n) = speed {
                if !(1..=20).contains(&n) {
                    return Err("Velocidade inválida.".into());
                }
                if SystemParametersInfoW(
                    SPI_SETMOUSESPEED,
                    0,
                    n as usize as *mut _,
                    SPIF_UPDATEINIFILE | SPIF_SENDCHANGE,
                ) == 0
                {
                    return Err("O Windows recusou a alteração.".into());
                }
            }
            if SystemParametersInfoW(SPI_GETMOUSESPEED, 0, (&mut value as *mut u32).cast(), 0) == 0
            {
                return Err("Falha ao ler a velocidade.".into());
            }
        }
        Ok(value)
    }
    #[tauri::command]
    async fn tablet_area(request: serde_json::Value) -> Result<serde_json::Value, String> {
        tauri::async_runtime::spawn_blocking(move || crate::tablet::area(request))
            .await
            .map_err(|e| e.to_string())?
    }
    use serde_json::{json, Value};
    use std::{
        io::{self, BufRead},
        sync::Mutex,
    };
    use tauri::{Emitter, Manager};

    #[tauri::command]
    async fn mouse_profile(request: Value) -> Result<Value, String> {
        tauri::async_runtime::spawn_blocking(move || {
            use std::{
                io::Write,
                process::{Command, Stdio},
            };
            static LOCK: Mutex<()> = Mutex::new(());
            let _guard = LOCK.lock().map_err(|_| "Editor indisponível")?;
            let path = std::env::current_exe()
                .map_err(|e| e.to_string())?
                .with_file_name("onboardcore-daemon.exe");
            let mut child = Command::new(path)
                .arg("--mouse-profile")
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .spawn()
                .map_err(|e| e.to_string())?;
            child
                .stdin
                .take()
                .unwrap()
                .write_all(request.to_string().as_bytes())
                .map_err(|e| e.to_string())?;
            let output = child.wait_with_output().map_err(|e| e.to_string())?;
            let result: Value =
                serde_json::from_slice(&output.stdout).map_err(|_| "Sem resposta do editor")?;
            if let Some(error) = result["error"].as_str() {
                Err(error.to_owned())
            } else {
                Ok(result["ok"].clone())
            }
        })
        .await
        .map_err(|e| e.to_string())?
    }
    #[tauri::command]
    fn snapshot(state: tauri::State<'_, Mutex<Value>>) -> Value {
        state.lock().unwrap().clone()
    }

    #[tauri::command]
    fn panel_size(window: tauri::WebviewWindow, mini: bool) -> Result<(), String> {
        let size = if mini { (382., 400.) } else { (960., 670.) };
        window
            .set_size(tauri::LogicalSize::new(size.0, size.1))
            .map_err(|e| e.to_string())?;
        if mini {
            if let (Ok(p), Ok(scale)) = (window.cursor_position(), window.scale_factor()) {
                if let Ok(Some(monitor)) = window.monitor_from_point(p.x, p.y) {
                    let work = monitor.work_area();
                    let right = work.position.x + work.size.width as i32;
                    let bottom = work.position.y + work.size.height as i32;
                    let x = (p.x as i32)
                        .min(right - (size.0 * scale) as i32)
                        .max(work.position.x);
                    let y = (p.y as i32)
                        .min(bottom - (size.1 * scale) as i32)
                        .max(work.position.y);
                    window
                        .set_position(tauri::PhysicalPosition::new(x, y))
                        .map_err(|e| e.to_string())?;
                }
            }
        } else {
            window.center().map_err(|e| e.to_string())?;
        }
        window.show().map_err(|e| e.to_string())?;
        window.unminimize().map_err(|e| e.to_string())?;
        window.set_focus().map_err(|e| e.to_string())
    }
    pub fn run() {
        let mini = std::env::args().any(|a| a == "--mini");
        tauri::Builder::default()
            .manage(Arc::new(Session::default()))
            .manage(Mutex::new(json!({"version":1,"activation":0,"mini":mini,"devices":[],"error":"Aguardando o inventário do daemon."})))
            .invoke_handler(tauri::generate_handler![snapshot,panel_size,mouse_profile,tablet_area,pad_toggle,pad_status,pointer_speed,side_buttons,audio_outputs,open_delux_hub])
            .setup(|app|{
                let handle=app.handle().clone();
                std::thread::spawn(move ||{
                    for line in io::stdin().lock().lines().map_while(Result::ok) {
                        let Ok(frame)=serde_json::from_str::<Value>(&line) else {continue};
                        if frame["version"]!=1 || !frame["devices"].is_array(){continue;}
                        *handle.state::<Mutex<Value>>().lock().unwrap()=frame;
                        let _=handle.emit("inventory-changed",());
                    }
                    if let Ok(mut frame)=handle.state::<Mutex<Value>>().lock(){
                        frame["error"]=json!("Daemon desconectado. Abra o inventário pela tray.");
                        frame["devices"]=json!([]);
                    }
                    let _=handle.emit("inventory-changed",());
                }); Ok(())
            }).run(tauri::generate_context!()).expect("Falha ao iniciar a UI");
    }
}
#[cfg(windows)]
fn main() {
    desktop::run();
}
#[cfg(not(windows))]
fn main() {
    eprintln!("A janela Tauri deste MVP requer Windows. Para prévia, abra frontend/index.html.");
}
