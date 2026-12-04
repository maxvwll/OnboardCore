#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]
#[cfg(any(windows, test))]
mod ds4;
#[cfg(windows)]
mod headset;
#[cfg(windows)]
mod logitech;
#[cfg(windows)]
mod pnp;
#[cfg(any(windows, test))]
mod profile_data;
#[cfg(windows)]
mod remap;
#[cfg(windows)]
mod telemetry;
#[cfg(windows)]
mod tray;
#[cfg(any(windows, test))]
mod units;
#[cfg(windows)]
mod windows_host;
#[cfg(windows)]
fn main() -> std::io::Result<()> {
    if std::env::args().nth(1).as_deref() == Some("--mouse-profile") {
        let request: serde_json::Value =
            serde_json::from_reader(std::io::stdin()).map_err(std::io::Error::other)?;
        let edit = if request["driver"] == "razer" {
            telemetry::edit(request)
        } else {
            logitech::edit(request)
        };
        let reply = match edit {
            Ok(value) => serde_json::json!({"ok":value}),
            Err(error) => serde_json::json!({"error":error}),
        };
        return serde_json::to_writer(std::io::stdout(), &reply).map_err(std::io::Error::other);
    }
    windows_host::run()
}
#[cfg(not(windows))]
fn main() {
    eprintln!("O daemon requer Windows 10/11 x64. O core e os mocks são portáveis.");
}
