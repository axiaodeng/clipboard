use tauri::{AppHandle, State};
use tauri_plugin_clipboard_manager::ClipboardExt;

use crate::store::{AppState, ClipResponse};
use crate::window;

#[tauri::command]
pub fn list_clips(state: State<'_, AppState>) -> Result<ClipResponse, String> {
  let store = state
    .store
    .lock()
    .map_err(|_| "读取剪贴板存储失败。".to_string())?;

  Ok(ClipResponse {
    clips: store.sorted_clips(),
    warning: state.warning(),
  })
}

#[tauri::command]
pub fn create_clip(content: String, state: State<'_, AppState>) -> Result<ClipResponse, String> {
  let mut store = state
    .store
    .lock()
    .map_err(|_| "写入剪贴板存储失败。".to_string())?;

  let normalized = content.trim().to_string();

  if normalized.is_empty() {
    return Err("保存内容不能为空。".to_string());
  }

  store.create_clip(normalized)?;

  Ok(ClipResponse {
    clips: store.sorted_clips(),
    warning: state.warning(),
  })
}

#[tauri::command]
pub fn copy_clip(
  id: String,
  app: AppHandle,
  state: State<'_, AppState>,
) -> Result<ClipResponse, String> {
  let mut store = state
    .store
    .lock()
    .map_err(|_| "读取剪贴板存储失败。".to_string())?;

  let content = store
    .find_content(&id)
    .ok_or_else(|| "没有找到要复制的片段。".to_string())?;

  app
    .clipboard()
    .write_text(content)
    .map_err(|error| format!("写入系统剪贴板失败：{error}"))?;

  store.mark_copied(&id)?;
  window::hide_panel(&app).map_err(|error| error.to_string())?;

  Ok(ClipResponse {
    clips: store.sorted_clips(),
    warning: state.warning(),
  })
}

#[tauri::command]
pub fn hide_panel(app: AppHandle) -> Result<(), String> {
  window::hide_panel(&app).map_err(|error| error.to_string())
}
