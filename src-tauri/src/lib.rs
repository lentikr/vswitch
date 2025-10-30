#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
  tauri::Builder::default()
    .invoke_handler(tauri::generate_handler![get_version_state, switch_version])
    .run(tauri::generate_context!())
    .expect("error while running tauri application");
}

use serde::{Deserialize, Serialize};
use std::{
  fs,
  path::{Path, PathBuf},
};
use walkdir::WalkDir;

const VERSIONS_DIR: &str = "versions";
const CONFIG_FILE: &str = "state.json";
const MSG_TARGET_REQUIRED: &str = concat!(
  "\u{76EE}\u{6807}\u{7248}\u{672C}\u{540D}\u{79F0}\u{4E0D}\u{80FD}\u{4E3A}\u{7A7A}"
);
const MSG_PARENT_DIR_MISSING: &str = concat!(
  "\u{65E0}\u{6CD5}\u{5B9A}\u{4F4D}\u{7248}\u{672C}\u{76EE}\u{5F55}\u{7684}",
  "\u{4E0A}\u{7EA7}\u{8DEF}\u{5F84}"
);
const MSG_VERSION_DIR_MISSING_PREFIX: &str = concat!(
  "\u{672A}\u{627E}\u{5230}\u{540D}\u{4E3A}"
);
const MSG_VERSION_DIR_MISSING_SUFFIX: &str = concat!(
  "\u{7684}\u{7248}\u{672C}\u{76EE}\u{5F55}"
);
const MSG_ROOT_UNRESOLVED: &str = concat!(
  "\u{65E0}\u{6CD5}\u{786E}\u{5B9A}\u{9879}\u{76EE}\u{6839}\u{76EE}\u{5F55}"
);

#[derive(Debug, Serialize, Deserialize, Default)]
struct VersionConfig {
  current: Option<String>,
}

#[derive(Debug, Serialize, Default, Clone)]
struct VersionState {
  current: Option<String>,
  versions: Vec<String>,
}

#[derive(Debug, Serialize)]
struct SwitchReport {
  state: VersionState,
}

#[tauri::command]
fn get_version_state() -> Result<VersionState, String> {
  let versions_dir = resolve_versions_dir()?;
  let mut versions = list_versions(&versions_dir)?;
  versions.sort();

  let current = read_config(&versions_dir)?
    .filter(|name| versions.iter().any(|entry| entry == name));

  Ok(VersionState { current, versions })
}

#[tauri::command]
fn switch_version(target: String) -> Result<SwitchReport, String> {
  if target.trim().is_empty() {
    return Err(MSG_TARGET_REQUIRED.into());
  }

  let versions_dir = resolve_versions_dir()?;
  let root = versions_dir
    .parent()
    .ok_or_else(|| MSG_PARENT_DIR_MISSING.to_string())?
    .to_path_buf();

  let mut versions = list_versions(&versions_dir)?;
  versions.sort();

  if !versions.contains(&target) {
    return Err(format!(
      "{} `{target}` {}",
      MSG_VERSION_DIR_MISSING_PREFIX, MSG_VERSION_DIR_MISSING_SUFFIX
    ));
  }

  let current_opt = read_config(&versions_dir)?;
  if current_opt.as_deref() == Some(target.as_str()) {
    return Ok(SwitchReport {
      state: VersionState {
        current: current_opt,
        versions,
      },
    });
  }

  if let Some(current) = current_opt.as_deref() {
    let current_path = versions_dir.join(current);
    if current_path.is_dir() {
      move_active_items_back(&root, &current_path)?;
    }
  }

  copy_version_into_root(&root, &versions_dir.join(&target))?;

  write_config(&versions_dir, Some(&target))?;

  Ok(SwitchReport {
    state: VersionState {
      current: Some(target),
      versions,
    },
  })
}

fn resolve_versions_dir() -> Result<PathBuf, String> {
  let exe_dir = std::env::current_exe()
    .map_err(|e| e.to_string())?
    .parent()
    .ok_or_else(|| MSG_ROOT_UNRESOLVED.to_string())?
    .to_path_buf();

  let candidate = exe_dir.join(VERSIONS_DIR);
  if candidate.is_dir() {
    return Ok(candidate);
  }

  Err(format!(
    "\u{672A}\u{627E}\u{5230} vswitch \u{540C}\u{7EA7}\u{76EE}\u{5F55}\u{4E2D}\u{7684} versions \u{6587}\u{4EF6}\u{5939}"
  ))
}

fn list_versions(versions_dir: &Path) -> Result<Vec<String>, String> {
  let mut result = Vec::new();
  if !versions_dir.exists() {
    return Ok(result);
  }

  for entry in fs::read_dir(versions_dir).map_err(|e| e.to_string())? {
    let entry = entry.map_err(|e| e.to_string())?;
    if entry
      .file_type()
      .map_err(|e| e.to_string())?
      .is_dir()
    {
      if let Some(name) = entry.file_name().to_str() {
        if !name.starts_with('.') {
          result.push(name.to_string());
        }
      }
    }
  }

  Ok(result)
}

fn read_config(versions_dir: &Path) -> Result<Option<String>, String> {
  let config_path = versions_dir.join(CONFIG_FILE);
  if !config_path.exists() {
    return Ok(None);
  }
  let content = fs::read_to_string(&config_path).map_err(|e| e.to_string())?;
  let cfg: VersionConfig = serde_json::from_str(&content).map_err(|e| e.to_string())?;
  Ok(cfg.current)
}

fn write_config(versions_dir: &Path, current: Option<&str>) -> Result<(), String> {
  let cfg = VersionConfig {
    current: current.map(|s| s.to_string()),
  };
  let json = serde_json::to_string_pretty(&cfg).map_err(|e| e.to_string())?;
  fs::write(versions_dir.join(CONFIG_FILE), json).map_err(|e| e.to_string())
}

fn move_active_items_back(root: &Path, version_dir: &Path) -> Result<(), String> {
  use std::collections::BTreeSet;

  let files = collect_version_files(version_dir)?;
  let dirs = collect_version_dirs(version_dir)?;

  let mut top_entries: BTreeSet<PathBuf> = BTreeSet::new();

  for relative in files.iter().chain(dirs.iter()) {
    if let Some(component) = relative.components().next() {
      let entry = PathBuf::from(component.as_os_str());
      top_entries.insert(entry);
    }
  }

  for entry in top_entries {
    let src = root.join(&entry);
    if !src.exists() {
      continue;
    }

    let dest = version_dir.join(&entry);
    if let Some(parent) = dest.parent() {
      fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    if dest.exists() {
      if dest.is_dir() {
        fs::remove_dir_all(&dest).map_err(|e| e.to_string())?;
      } else {
        fs::remove_file(&dest).map_err(|e| e.to_string())?;
      }
    }

    fs::rename(&src, &dest).map_err(|e| e.to_string())?;
  }

  Ok(())
}

fn copy_version_into_root(root: &Path, version_dir: &Path) -> Result<(), String> {
  for relative in collect_version_dirs(version_dir)? {
    let dest_dir = root.join(&relative);
    if dest_dir.exists() {
      if dest_dir.is_dir() {
        fs::remove_dir_all(&dest_dir).map_err(|e| e.to_string())?;
      } else {
        fs::remove_file(&dest_dir).map_err(|e| e.to_string())?;
      }
    }
    fs::create_dir_all(&dest_dir).map_err(|e| e.to_string())?;
  }

  for relative in collect_version_files(version_dir)? {
    let src = version_dir.join(&relative);
    let dest = root.join(&relative);
    if let Some(parent) = dest.parent() {
      fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    if dest.exists() {
      if dest.is_file() {
        fs::remove_file(&dest).map_err(|e| e.to_string())?;
      } else {
        fs::remove_dir_all(&dest).map_err(|e| e.to_string())?;
      }
    }
    fs::copy(&src, &dest)
      .map_err(|e| e.to_string())
      .map(|_| ())?;
  }
  Ok(())
}

fn collect_version_files(version_dir: &Path) -> Result<Vec<PathBuf>, String> {
  if !version_dir.exists() {
    return Ok(Vec::new());
  }

  let mut files = Vec::new();
  for entry in WalkDir::new(version_dir)
    .into_iter()
    .filter_map(|e| e.ok())
  {
    if entry.file_type().is_file() {
      let rel = entry
        .path()
        .strip_prefix(version_dir)
        .map_err(|e| e.to_string())?
        .to_path_buf();
      files.push(rel);
    }
  }
  Ok(files)
}

fn collect_version_dirs(version_dir: &Path) -> Result<Vec<PathBuf>, String> {
  if !version_dir.exists() {
    return Ok(Vec::new());
  }

  let mut dirs = Vec::new();
  for entry in WalkDir::new(version_dir)
    .min_depth(1)
    .into_iter()
    .filter_map(|e| e.ok())
  {
    if entry.file_type().is_dir() {
      let rel = entry
        .path()
        .strip_prefix(version_dir)
        .map_err(|e| e.to_string())?
        .to_path_buf();
      dirs.push(rel);
    }
  }

  dirs.sort_by(|a, b| {
    let depth_a = a.components().count();
    let depth_b = b.components().count();
    depth_a
      .cmp(&depth_b)
      .then_with(|| a.as_os_str().cmp(b.as_os_str()))
  });

  Ok(dirs)
}
