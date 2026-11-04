use std::fs;
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Clone, Copy, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum ClipAction {
  Text,
  Edge,
  Chrome,
}

impl Default for ClipAction {
  fn default() -> Self {
    Self::Text
  }
}

#[derive(Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Clip {
  id: String,
  content: String,
  #[serde(default)]
  action: ClipAction,
  copy_count: u64,
  created_at: DateTime<Utc>,
  updated_at: DateTime<Utc>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ClipResponse {
  pub clips: Vec<Clip>,
  pub warning: Option<String>,
}

pub struct AppState {
  pub store: Mutex<ClipStore>,
  pub warning: Mutex<Option<String>>,
}

pub struct ClipStore {
  items: Vec<Clip>,
  path: PathBuf,
}

impl AppState {
  pub fn warning(&self) -> Option<String> {
    self.warning.lock().ok().and_then(|warning| warning.clone())
  }

  pub fn set_warning(&self, warning: Option<String>) {
    if let Ok(mut current) = self.warning.lock() {
      *current = warning;
    }
  }
}

impl ClipStore {
  pub fn new() -> Self {
    let path = clips_file_path().unwrap_or_else(|_| PathBuf::from("data").join("clips.json"));
    let items = load_clips(&path).unwrap_or_default();
    Self { items, path }
  }

  pub fn sorted_clips(&self) -> Vec<Clip> {
    let mut items = self.items.clone();
    items.sort_by(|left, right| {
      right
        .copy_count
        .cmp(&left.copy_count)
        .then_with(|| right.updated_at.cmp(&left.updated_at))
    });
    items
  }

  pub fn create_clip(&mut self, content: String, action: ClipAction) -> Result<(), String> {
    let now = Utc::now();
    self.items.push(Clip {
      id: Uuid::new_v4().to_string(),
      content,
      action,
      copy_count: 0,
      created_at: now,
      updated_at: now,
    });
    self.persist()
  }

  pub fn find_clip(&self, id: &str) -> Option<(String, ClipAction)> {
    self
      .items
      .iter()
      .find(|item| item.id == id)
      .map(|item| (item.content.clone(), item.action))
  }

  pub fn mark_used(&mut self, id: &str) -> Result<(), String> {
    let clip = self
      .items
      .iter_mut()
      .find(|item| item.id == id)
      .ok_or_else(|| "没有找到对应片段。".to_string())?;

    clip.copy_count += 1;
    clip.updated_at = Utc::now();
    self.persist()
  }

  fn persist(&self) -> Result<(), String> {
    if let Some(parent) = self.path.parent() {
      fs::create_dir_all(parent).map_err(|error| format!("创建数据目录失败：{error}"))?;
    }

    let payload =
      serde_json::to_string_pretty(&self.items).map_err(|error| format!("序列化数据失败：{error}"))?;

    fs::write(&self.path, payload).map_err(|error| format!("写入数据文件失败：{error}"))
  }
}

fn clips_file_path() -> Result<PathBuf, String> {
  let executable = std::env::current_exe().map_err(|error| format!("读取程序路径失败：{error}"))?;
  let directory = executable
    .parent()
    .ok_or_else(|| "无法确定程序所在目录。".to_string())?;

  Ok(directory.join("data").join("clips.json"))
}

fn load_clips(path: &PathBuf) -> Result<Vec<Clip>, String> {
  if let Some(parent) = path.parent() {
    fs::create_dir_all(parent).map_err(|error| format!("创建数据目录失败：{error}"))?;
  }

  if !path.exists() {
    fs::write(path, "[]").map_err(|error| format!("初始化数据文件失败：{error}"))?;
    return Ok(Vec::new());
  }

  let raw = fs::read_to_string(path).map_err(|error| format!("读取数据文件失败：{error}"))?;

  if raw.trim().is_empty() {
    fs::write(path, "[]").map_err(|error| format!("修复空数据文件失败：{error}"))?;
    return Ok(Vec::new());
  }

  match serde_json::from_str::<Vec<Clip>>(&raw) {
    Ok(items) => Ok(items),
    Err(_) => {
      let broken_name = format!("clips.broken.{}.json", unix_timestamp());
      let broken_path = path.with_file_name(broken_name);

      fs::rename(path, broken_path).map_err(|error| format!("备份损坏文件失败：{error}"))?;
      fs::write(path, "[]").map_err(|error| format!("重建数据文件失败：{error}"))?;

      Ok(Vec::new())
    }
  }
}

fn unix_timestamp() -> u64 {
  SystemTime::now()
    .duration_since(UNIX_EPOCH)
    .map(|duration| duration.as_secs())
    .unwrap_or(0)
}
