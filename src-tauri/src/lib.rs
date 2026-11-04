mod commands;
mod store;
mod window;

use std::sync::Mutex;

use tauri::menu::{CheckMenuItemBuilder, MenuBuilder, MenuItemBuilder};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager, WindowEvent};
use tauri_plugin_autostart::ManagerExt;
use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Modifiers, Shortcut, ShortcutState};

use crate::store::AppState;

const OPEN_MENU_ID: &str = "open";
const AUTOSTART_MENU_ID: &str = "autostart";
const QUIT_MENU_ID: &str = "quit";

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
  tauri::Builder::default()
    .plugin(tauri_plugin_log::Builder::default().level(log::LevelFilter::Info).build())
    .plugin(
      tauri_plugin_global_shortcut::Builder::new()
        .with_handler(|app, _, event| {
          if event.state == ShortcutState::Pressed {
            let _ = window::toggle_panel(app);
          }
        })
        .build(),
    )
    .plugin(tauri_plugin_autostart::init(
      tauri_plugin_autostart::MacosLauncher::LaunchAgent,
      None,
    ))
    .plugin(tauri_plugin_clipboard_manager::init())
    .manage(AppState {
      store: Mutex::new(store::ClipStore::new()),
      warning: Mutex::new(None),
    })
    .invoke_handler(tauri::generate_handler![
      commands::list_clips,
      commands::create_clip,
      commands::use_clip,
      commands::hide_panel
    ])
    .setup(|app| {
      build_tray(app)?;
      register_shortcut(app.handle());
      Ok(())
    })
    .on_window_event(|window, event| match event {
      WindowEvent::CloseRequested { api, .. } => {
        api.prevent_close();
        let _ = window.hide();
      }
      WindowEvent::Focused(false) => {
        let _ = window.hide();
      }
      _ => {}
    })
    .run(tauri::generate_context!())
    .expect("error while running tauri application");
}

fn build_tray(app: &mut tauri::App) -> tauri::Result<()> {
  let open = MenuItemBuilder::with_id(OPEN_MENU_ID, "打开面板").build(app)?;
  let quit = MenuItemBuilder::with_id(QUIT_MENU_ID, "退出").build(app)?;
  let autostart = CheckMenuItemBuilder::with_id(AUTOSTART_MENU_ID, "开机自启")
    .checked(app.autolaunch().is_enabled().unwrap_or(false))
    .build(app)?;
  let menu = MenuBuilder::new(app).items(&[&open, &autostart, &quit]).build()?;
  let autostart_item = autostart.clone();

  let mut tray = TrayIconBuilder::new()
    .tooltip("Dev Clipboard")
    .menu(&menu)
    .show_menu_on_left_click(false)
    .on_menu_event(move |app, event| match event.id.as_ref() {
      OPEN_MENU_ID => {
        let _ = window::show_panel(app);
      }
      AUTOSTART_MENU_ID => {
        let manager = app.autolaunch();
        let enabled = manager.is_enabled().unwrap_or(false);
        let result = if enabled { manager.disable() } else { manager.enable() };
        if let Err(error) = result {
          log::error!("切换开机自启失败：{error}");
        }
        let _ = autostart_item.set_checked(manager.is_enabled().unwrap_or(false));
      }
      QUIT_MENU_ID => {
        app.exit(0);
      }
      _ => {}
    })
    .on_tray_icon_event(|tray, event| {
      if matches!(
        event,
        TrayIconEvent::Click {
          button: MouseButton::Left,
          button_state: MouseButtonState::Up,
          ..
        }
      ) {
        let _ = window::toggle_panel(tray.app_handle());
      }
    });

  if let Some(icon) = app.default_window_icon() {
    tray = tray.icon(icon.clone());
  }

  tray.build(app)?;

  Ok(())
}

fn register_shortcut(app: &AppHandle) {
  let state = app.state::<AppState>();
  let shortcut = Shortcut::new(Some(Modifiers::CONTROL), Code::KeyM);

  if let Err(error) = app.global_shortcut().register(shortcut) {
    let message = format!("全局快捷键 Ctrl + M 注册失败：{error}");
    state.set_warning(Some(message.clone()));
    let _ = app.emit("shortcut-warning", message);
  }
}
