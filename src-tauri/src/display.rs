//! Monitor discovery and placement of the output window.

use gracebeam_core::Error;
use serde::Serialize;
use tauri::{AppHandle, LogicalSize, Manager, Monitor, WebviewWindow};

pub const LIVE_LABEL: &str = "live";

#[derive(Serialize)]
pub struct MonitorInfo {
    index: usize,
    name: String,
    width: u32,
    height: u32,
    x: i32,
    y: i32,
    scale: f64,
    primary: bool,
    operator: bool,
}

fn err(e: impl std::fmt::Display) -> Error {
    Error::invalid(e.to_string())
}

fn live_window(app: &AppHandle) -> Result<WebviewWindow, Error> {
    app.get_webview_window(LIVE_LABEL).ok_or_else(|| Error::invalid("Jendela layar proyektor tidak ditemukan"))
}

fn same(a: &Monitor, b: &Monitor) -> bool {
    a.position() == b.position() && a.size() == b.size()
}

#[tauri::command]
pub fn list_monitors(app: AppHandle) -> Result<Vec<MonitorInfo>, Error> {
    let monitors = app.available_monitors().map_err(err)?;
    let primary = app.primary_monitor().map_err(err)?;
    let operator = app
        .get_webview_window("main")
        .and_then(|w| w.current_monitor().ok().flatten());
    Ok(monitors
        .iter()
        .enumerate()
        .map(|(index, m)| MonitorInfo {
            index,
            name: m.name().cloned().unwrap_or_else(|| format!("Monitor {}", index + 1)),
            width: m.size().width,
            height: m.size().height,
            x: m.position().x,
            y: m.position().y,
            scale: m.scale_factor(),
            primary: primary.as_ref().is_some_and(|p| same(p, m)),
            operator: operator.as_ref().is_some_and(|o| same(o, m)),
        })
        .collect())
}

/// Show the output window. With `monitor = Some(i)` it goes full-screen on that monitor.
/// With `None` it picks the first monitor that is not the operator's; if there is only one
/// monitor it opens as a normal 960×540 window so the operator screen stays usable.
/// Returns the index of the monitor used, or `None` for windowed mode.
#[tauri::command]
pub fn show_live(app: AppHandle, monitor: Option<usize>) -> Result<Option<usize>, Error> {
    let win = live_window(&app)?;
    let monitors = app.available_monitors().map_err(err)?;
    let operator = app
        .get_webview_window("main")
        .and_then(|w| w.current_monitor().ok().flatten());

    let target = match monitor {
        Some(i) => Some(i).filter(|i| *i < monitors.len()),
        None => monitors
            .iter()
            .position(|m| !operator.as_ref().is_some_and(|o| same(o, m))),
    };

    match target {
        Some(i) => {
            let m = &monitors[i];
            win.set_fullscreen(false).map_err(err)?;
            win.set_position(*m.position()).map_err(err)?;
            // Also size it to the monitor, for window managers that ignore full-screen requests.
            win.set_size(*m.size()).map_err(err)?;
            win.show().map_err(err)?;
            win.set_fullscreen(true).map_err(err)?;
            Ok(Some(i))
        }
        None => {
            win.set_fullscreen(false).map_err(err)?;
            win.set_size(LogicalSize::new(960.0, 540.0)).map_err(err)?;
            win.show().map_err(err)?;
            Ok(None)
        }
    }
}

#[tauri::command]
pub fn hide_live(app: AppHandle) -> Result<(), Error> {
    let win = live_window(&app)?;
    win.set_fullscreen(false).map_err(err)?;
    win.hide().map_err(err)
}

#[tauri::command]
pub fn live_visible(app: AppHandle) -> Result<bool, Error> {
    live_window(&app)?.is_visible().map_err(err)
}
