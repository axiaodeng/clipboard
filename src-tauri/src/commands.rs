use std::path::PathBuf;
use std::process::Command;

use tauri::{AppHandle, State};
use tauri_plugin_clipboard_manager::ClipboardExt;

use crate::store::{AppState, ClipAction, ClipResponse};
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
pub fn create_clip(
  content: String,
  action: ClipAction,
  state: State<'_, AppState>,
) -> Result<ClipResponse, String> {
  let mut store = state
    .store
    .lock()
    .map_err(|_| "写入剪贴板存储失败。".to_string())?;

  let normalized = content.trim().to_string();

  if normalized.is_empty() {
    return Err("保存内容不能为空。".to_string());
  }

  if !matches!(action, ClipAction::Text) {
    let lowercase = normalized.to_ascii_lowercase();
    if !lowercase.starts_with("http://") && !lowercase.starts_with("https://") {
      return Err("使用浏览器打开时，请输入以 http:// 或 https:// 开头的链接。".to_string());
    }
  }

  store.create_clip(normalized, action)?;

  Ok(ClipResponse {
    clips: store.sorted_clips(),
    warning: state.warning(),
  })
}

#[tauri::command]
pub fn use_clip(
  id: String,
  app: AppHandle,
  state: State<'_, AppState>,
) -> Result<ClipResponse, String> {
  let mut store = state
    .store
    .lock()
    .map_err(|_| "读取剪贴板存储失败。".to_string())?;

  let (content, action) = store
    .find_clip(&id)
    .ok_or_else(|| "没有找到要使用的片段。".to_string())?;

  match action {
    ClipAction::Text => app
      .clipboard()
      .write_text(content)
      .map_err(|error| format!("写入系统剪贴板失败：{error}"))?,
    ClipAction::Edge | ClipAction::Chrome => open_in_browser(action, &content)?,
  }

  store.mark_used(&id)?;
  window::hide_panel(&app).map_err(|error| error.to_string())?;

  // 文本片段：面板隐藏后焦点回到之前的输入框，模拟 Ctrl+V 直接粘贴
  #[cfg(windows)]
  if matches!(action, ClipAction::Text) {
    std::thread::spawn(|| {
      use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
        SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYEVENTF_KEYUP, VK_CONTROL,
      };
      use windows_sys::Win32::UI::WindowsAndMessaging::{GetClassNameW, GetForegroundWindow};

      std::thread::sleep(std::time::Duration::from_millis(150));

      // 除桌面/任务栏或没有前台窗口外，一律粘贴（终端、企微等自绘控件无法识别输入框）
      let skip = unsafe {
        let hwnd = GetForegroundWindow();
        if hwnd.is_null() {
          true
        } else {
          let mut buffer = [0u16; 64];
          let length = GetClassNameW(hwnd, buffer.as_mut_ptr(), buffer.len() as i32).max(0) as usize;
          matches!(
            String::from_utf16_lossy(&buffer[..length]).as_str(),
            "Progman" | "WorkerW" | "Shell_TrayWnd" | "Shell_SecondaryTrayWnd"
          )
        }
      };

      if skip {
        return;
      }

      let key = |vk: u16, flags: u32| INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
          ki: KEYBDINPUT { wVk: vk, wScan: 0, dwFlags: flags, time: 0, dwExtraInfo: 0 },
        },
      };
      let inputs = [
        key(VK_CONTROL, 0),
        key(b'V' as u16, 0),
        key(b'V' as u16, KEYEVENTF_KEYUP),
        key(VK_CONTROL, KEYEVENTF_KEYUP),
      ];
      unsafe {
        SendInput(inputs.len() as u32, inputs.as_ptr(), std::mem::size_of::<INPUT>() as i32);
      }
    });
  }

  Ok(ClipResponse {
    clips: store.sorted_clips(),
    warning: state.warning(),
  })
}

fn open_in_browser(action: ClipAction, url: &str) -> Result<(), String> {
  let (file_name, relative_path, browser_name) = match action {
    ClipAction::Edge => (
      "msedge.exe",
      &["Microsoft", "Edge", "Application", "msedge.exe"][..],
      "Microsoft Edge",
    ),
    ClipAction::Chrome => (
      "chrome.exe",
      &["Google", "Chrome", "Application", "chrome.exe"][..],
      "Google Chrome",
    ),
    ClipAction::Text => return Err("文本片段不能作为浏览器链接打开。".to_string()),
  };

  let mut candidates = Vec::new();
  for variable in ["ProgramFiles", "ProgramFiles(x86)", "LOCALAPPDATA"] {
    if let Some(base) = std::env::var_os(variable) {
      let mut path = PathBuf::from(base);
      for segment in relative_path {
        path.push(segment);
      }
      candidates.push(path);
    }
  }

  let executable = candidates
    .into_iter()
    .find(|path| path.is_file())
    .unwrap_or_else(|| PathBuf::from(file_name));

  Command::new(executable)
    .arg(url)
    .spawn()
    .map(|_| ())
    .map_err(|error| format!("无法启动 {browser_name}，请确认浏览器已经安装：{error}"))
}

#[tauri::command]
pub fn hide_panel(app: AppHandle) -> Result<(), String> {
  window::hide_panel(&app).map_err(|error| error.to_string())
}
