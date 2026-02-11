use crate::desktop_widget::DesktopWidgetSettings;
use anyhow::Context;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};
use tauri::Manager;

const CONFIG_FILE_NAME: &str = "desk-widget.config.json";

static CONFIG_PATH: OnceLock<PathBuf> = OnceLock::new();
static CONFIG_LOCK: OnceLock<Mutex<()>> = OnceLock::new();

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AppConfig {
    pub desktop_widget_settings: DesktopWidgetSettings,
    pub yunyi_api_keys: Vec<String>,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            desktop_widget_settings: DesktopWidgetSettings::default(),
            yunyi_api_keys: vec![],
        }
    }
}

pub fn init(app: &tauri::AppHandle) -> anyhow::Result<()> {
    let app_data_dir = app.path().app_data_dir().context("获取应用数据目录失败")?;
    std::fs::create_dir_all(&app_data_dir).context("创建应用数据目录失败")?;

    let config_path = app_data_dir.join(CONFIG_FILE_NAME);
    CONFIG_PATH
        .set(config_path)
        .map_err(|_| anyhow::anyhow!("配置路径已初始化"))?;
    CONFIG_LOCK.get_or_init(|| Mutex::new(()));
    Ok(())
}

fn config_path() -> Result<&'static PathBuf, String> {
    CONFIG_PATH
        .get()
        .ok_or_else(|| "配置路径未初始化（请检查 tauri setup 是否调用 config::init）".to_string())
}

fn config_lock() -> &'static Mutex<()> {
    CONFIG_LOCK.get_or_init(|| Mutex::new(()))
}

fn load_config_unlocked(path: &PathBuf) -> Result<AppConfig, String> {
    if !path.exists() {
        return Ok(AppConfig::default());
    }

    let text = std::fs::read_to_string(path).map_err(|e| format!("读取配置文件失败：{}", e))?;
    match serde_json::from_str::<AppConfig>(&text) {
        Ok(cfg) => Ok(cfg),
        Err(e) => {
            log::warn!("解析配置文件失败，将使用默认值：{}", e);
            Ok(AppConfig::default())
        }
    }
}

fn save_config_unlocked(path: &PathBuf, cfg: &AppConfig) -> Result<(), String> {
    let json = serde_json::to_string_pretty(cfg).map_err(|e| format!("序列化配置失败：{}", e))?;
    let tmp = path.with_extension("json.tmp");

    std::fs::write(&tmp, json.as_bytes()).map_err(|e| format!("写入临时配置失败：{}", e))?;

    // Windows 下 rename 覆盖可能失败：尝试删除旧文件后再替换
    if let Err(e) = std::fs::rename(&tmp, path) {
        if path.exists() {
            let _ = std::fs::remove_file(path);
        }
        std::fs::rename(&tmp, path).map_err(|_| format!("替换配置文件失败：{}", e))?;
    }

    Ok(())
}

fn update_config_sync<T, F>(f: F) -> Result<T, String>
where
    F: FnOnce(&mut AppConfig) -> Result<T, String>,
{
    let _guard = config_lock()
        .lock()
        .map_err(|_| "获取配置文件锁失败".to_string())?;
    let path = config_path()?.clone();

    let mut cfg = load_config_unlocked(&path)?;
    let out = f(&mut cfg)?;
    save_config_unlocked(&path, &cfg)?;
    Ok(out)
}

fn read_config_sync<T, F>(f: F) -> Result<T, String>
where
    F: FnOnce(&AppConfig) -> Result<T, String>,
{
    let _guard = config_lock()
        .lock()
        .map_err(|_| "获取配置文件锁失败".to_string())?;
    let path = config_path()?.clone();

    let cfg = load_config_unlocked(&path)?;
    f(&cfg)
}

fn normalize_yunyi_api_keys(keys: Vec<String>) -> Vec<String> {
    let mut seen = HashSet::<String>::new();
    let mut out = Vec::new();
    for key in keys {
        let key = key.trim().to_string();
        if key.is_empty() {
            continue;
        }
        if seen.insert(key.clone()) {
            out.push(key);
        }
    }
    out
}

pub async fn load_desktop_widget_settings() -> Result<DesktopWidgetSettings, String> {
    tauri::async_runtime::spawn_blocking(|| read_config_sync(|cfg| Ok(cfg.desktop_widget_settings.clone())))
    .await
    .map_err(|e| format!("后台任务执行失败：{}", e))?
}

pub async fn save_desktop_widget_settings(settings: DesktopWidgetSettings) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || {
        update_config_sync(|cfg| {
            cfg.desktop_widget_settings = settings;
            Ok(())
        })
    })
    .await
    .map_err(|e| format!("后台任务执行失败：{}", e))?
}

pub async fn load_yunyi_api_keys() -> Result<Vec<String>, String> {
    tauri::async_runtime::spawn_blocking(|| read_config_sync(|cfg| Ok(cfg.yunyi_api_keys.clone())))
        .await
        .map_err(|e| format!("后台任务执行失败：{}", e))?
}

pub async fn save_yunyi_api_keys(keys: Vec<String>) -> Result<Vec<String>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        update_config_sync(|cfg| {
            let keys = normalize_yunyi_api_keys(keys);
            cfg.yunyi_api_keys = keys.clone();
            Ok(keys)
        })
    })
    .await
    .map_err(|e| format!("后台任务执行失败：{}", e))?
}
