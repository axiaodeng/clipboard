use tauri::{AppHandle, Manager};

pub fn toggle_panel(app: &AppHandle) -> tauri::Result<()> {
  let window = app
    .get_webview_window("main")
    .ok_or_else(|| tauri::Error::AssetNotFound("main".into()))?;

  if window.is_visible()? {
    window.hide()?;
    return Ok(());
  }

  show_panel(app)
}

pub fn show_panel(app: &AppHandle) -> tauri::Result<()> {
  let window = app
    .get_webview_window("main")
    .ok_or_else(|| tauri::Error::AssetNotFound("main".into()))?;

  window.center()?;
  window.show()?;
  window.set_focus()?;

  Ok(())
}

pub fn hide_panel(app: &AppHandle) -> tauri::Result<()> {
  if let Some(window) = app.get_webview_window("main") {
    window.hide()?;
  }

  Ok(())
}
