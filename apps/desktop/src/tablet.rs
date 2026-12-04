//! OpenTabletDriver 0.6.7 CLI. Opera somente quando o usuário abre o editor.
use serde_json::{json, Value};
use std::{
    fs,
    os::windows::process::CommandExt,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::Mutex,
    time::{Duration, Instant},
};
use windows_sys::Win32::{
    Foundation::*,
    System::{Diagnostics::ToolHelp::*, Threading::*},
};
type R<T> = Result<T, String>;
const TABLET: &str = "Wacom CTL-472";
fn existing() -> R<PathBuf> {
    unsafe {
        let snap = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if snap == INVALID_HANDLE_VALUE {
            return Err("Falha ao consultar os drivers em execução.".into());
        }
        let mut entry = PROCESSENTRY32W {
            dwSize: std::mem::size_of::<PROCESSENTRY32W>() as u32,
            ..Default::default()
        };
        let mut ok = Process32FirstW(snap, &mut entry);
        let mut found = None;
        while ok != 0 {
            let n = entry
                .szExeFile
                .iter()
                .position(|v| *v == 0)
                .unwrap_or(entry.szExeFile.len());
            if String::from_utf16_lossy(&entry.szExeFile[..n])
                .eq_ignore_ascii_case("OpenTabletDriver.Daemon.exe")
            {
                let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, entry.th32ProcessID);
                if !h.is_null() {
                    let mut buf = vec![0u16; 32768];
                    let mut count = buf.len() as u32;
                    if QueryFullProcessImageNameW(h, 0, buf.as_mut_ptr(), &mut count) != 0 {
                        let path = PathBuf::from(String::from_utf16_lossy(&buf[..count as usize]))
                            .with_file_name("OpenTabletDriver.Console.exe");
                        if path.is_file() {
                            found = Some(path);
                        }
                    }
                    CloseHandle(h);
                }
                if found.is_some() {
                    break;
                }
            }
            ok = Process32NextW(snap, &mut entry);
        }
        CloseHandle(snap);
        found.ok_or_else(||"Abra o OpenTabletDriver 0.6.7 com a CTL-472 em modo absoluto. O console precisa estar na pasta do daemon do OTD.".into())
    }
}
fn command(exe: &Path) -> Command {
    let mut cmd = Command::new(exe);
    let dir = exe.parent().unwrap();
    cmd.current_dir(dir)
        .creation_flags(0x08000000)
        .env("DOTNET_SYSTEM_GLOBALIZATION_INVARIANT", "1");
    let runtime = dir.join("dotnet");
    if runtime.is_dir() {
        cmd.env("DOTNET_ROOT_X64", &runtime)
            .env("DOTNET_ROOT", &runtime);
    }
    cmd
}
// Um job do Windows encerra apenas o daemon iniciado por esta janela, inclusive em caso de crash.
fn bundled() -> R<PathBuf> {
    use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
    use windows_sys::Win32::System::JobObjects::*;
    static JOB: Mutex<Option<OwnedHandle>> = Mutex::new(None);
    let dir = std::env::current_exe()
        .map_err(|e| e.to_string())?
        .with_file_name("Extras")
        .join("Tablet");
    let cli = dir.join("OpenTabletDriver.Console.exe");
    if !cli.is_file() {
        return Err("Extraia o ZIP completo para usar a mesa.".into());
    }
    let mut cmd = command(&dir.join("OpenTabletDriver.Daemon.exe"));
    let mut child = cmd
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| e.to_string())?;
    unsafe {
        let raw = CreateJobObjectW(std::ptr::null(), std::ptr::null());
        if raw.is_null() {
            let _ = child.kill();
            return Err("Falha ao iniciar sessão da mesa.".into());
        }
        let job = OwnedHandle::from_raw_handle(raw);
        let mut info = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
        info.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
        if SetInformationJobObject(
            raw,
            JobObjectExtendedLimitInformation,
            (&info as *const _ as *const std::ffi::c_void).cast(),
            std::mem::size_of_val(&info) as u32,
        ) == 0
            || AssignProcessToJobObject(raw, child.as_raw_handle()) == 0
        {
            let _ = child.kill();
            return Err("O Windows recusou a sessão da mesa.".into());
        }
        *JOB.lock().unwrap() = Some(job);
    }
    Ok(cli)
}
fn invoke(cli: &Path, args: &[String]) -> R<()> {
    let mut child = command(cli)
        .args(args)
        .current_dir(cli.parent().unwrap())
        .creation_flags(0x08000000)
        .env("DOTNET_SYSTEM_GLOBALIZATION_INVARIANT", "1")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| e.to_string())?;
    let start = Instant::now();
    loop {
        if let Some(exit) = child.try_wait().map_err(|e| e.to_string())? {
            return if exit.success() {
                Ok(())
            } else {
                Err("O console do OTD recusou o comando.".into())
            };
        }
        if start.elapsed() > Duration::from_secs(10) {
            let _ = child.kill();
            let _ = child.wait();
            return Err("Tempo esgotado. Releia a área no OTD.".into());
        }
        std::thread::sleep(Duration::from_millis(40));
    }
}
fn current(cli: &Path) -> R<Value> {
    let temp = tempfile::NamedTempFile::new()
        .map_err(|e| e.to_string())?
        .into_temp_path();
    invoke(
        cli,
        &["savesettings".into(), temp.to_string_lossy().into_owned()],
    )?;
    let data = fs::read_to_string(&temp).map_err(|e| e.to_string())?;
    let settings: Value = serde_json::from_str(data.trim_start_matches('\u{feff}'))
        .map_err(|_| "Não foi possível ler as configurações do OTD.")?;
    let p = settings["Profiles"]
        .as_array()
        .and_then(|ps| ps.iter().find(|p| p["Tablet"] == TABLET))
        .ok_or("Perfil Wacom CTL-472 ausente. Conecte a mesa e aplique o perfil no OTD.")?;
    if !p["OutputMode"]["Path"]
        .as_str()
        .is_some_and(|x| x.ends_with(".AbsoluteMode"))
    {
        return Err("Selecione o modo absoluto no OpenTabletDriver.".into());
    }
    let a = &p["AbsoluteModeSettings"]["Tablet"];
    for k in ["Width", "Height", "X", "Y", "Rotation"] {
        if a[k].as_f64().is_none() {
            return Err("Formato de área incompatível.".into());
        }
    }
    Ok(a.clone())
}
pub fn area(request: Value) -> R<Value> {
    static LOCK: Mutex<()> = Mutex::new(());
    let _lock = LOCK.lock().map_err(|_| "Editor ocupado")?;
    let api = hidapi::HidApi::new().map_err(|e| e.to_string())?;
    if !api
        .device_list()
        .any(|d| (d.vendor_id(), d.product_id()) == (1386, 890))
    {
        return Err("Conecte a Wacom CTL-472 ao USB e abra o editor novamente.".into());
    }
    let (cli, started) = match existing() {
        Ok(cli) => (cli, false),
        Err(_) => (bundled()?, true),
    };
    let mut result = current(&cli);
    if started {
        for _ in 0..5 {
            if result.is_ok() {
                break;
            }
            std::thread::sleep(Duration::from_millis(450));
            result = current(&cli);
        }
    }
    let old = result?;
    let Some(next) = request.get("area") else {
        return Ok(old);
    };
    if ["Width", "Height", "X", "Y", "Rotation"]
        .iter()
        .any(|k| request["previous"][*k].as_f64() != old[*k].as_f64())
    {
        return Err("A área mudou no OTD. Reabra o editor.".into());
    }
    let mut vals = Vec::new();
    for k in ["Width", "Height", "X", "Y", "Rotation"] {
        vals.push(next[k].as_f64().ok_or("Área inválida")?)
    }
    let [w, h, x, y, r] = vals[..] else {
        unreachable!()
    };
    let (sin, cos) = r.to_radians().sin_cos();
    let dx = (w * cos.abs() + h * sin.abs()) / 2.;
    let dy = (w * sin.abs() + h * cos.abs()) / 2.;
    if w <= 0.
        || h <= 0.
        || r.abs() > 360.
        || x - dx < -0.001
        || y - dy < -0.001
        || x + dx > 152.001
        || y + dy > 95.001
    {
        return Err("A área rotacionada precisa caber nos 152 × 95 mm da CTL-472.".into());
    }
    let mut args = vec!["settabletarea".into(), TABLET.into()];
    args.extend(vals.iter().map(|v| v.to_string()));
    invoke(&cli, &args)?;
    let got = current(&cli)?;
    if ["Width", "Height", "X", "Y", "Rotation"]
        .iter()
        .zip(vals)
        .any(|(k, v)| (got[*k].as_f64().unwrap() - v).abs() > 0.001)
    {
        return Err("A releitura do OTD não confirmou a área. Confira no driver.".into());
    }
    Ok(json!(got))
}
