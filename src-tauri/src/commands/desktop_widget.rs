use crate::desktop_widget::{
    load_settings, load_yunyi_keys, mask_key, save_settings, save_yunyi_keys, DesktopWidgetSettings,
    DesktopWidgetSettingsView, DesktopWidgetState, NetworkAdapterInfo, YunyiUsageListView,
};
use tauri::Manager;

#[tauri::command]
pub async fn desktop_widget_load_settings(
    app: tauri::AppHandle,
    state: tauri::State<'_, DesktopWidgetState>,
) -> Result<DesktopWidgetSettingsView, String> {
    let settings = load_settings(&app).await?;
    *state.settings.write().await = settings.clone();

    let yunyi_keys = load_yunyi_keys().await.unwrap_or_default();
    *state.yunyi_keys.write().await = yunyi_keys.clone();
    let yunyi_key_previews = yunyi_keys.iter().map(|k| mask_key(k)).collect();

    Ok(DesktopWidgetSettingsView {
        settings,
        yunyi_key_previews,
    })
}

#[tauri::command]
pub async fn desktop_widget_save_settings(
    app: tauri::AppHandle,
    state: tauri::State<'_, DesktopWidgetState>,
    settings: DesktopWidgetSettings,
) -> Result<DesktopWidgetSettingsView, String> {
    save_settings(&app, &settings).await?;
    *state.settings.write().await = settings.clone();

    // 同步云驿 Key（配置文件内维护）
    let yunyi_keys = load_yunyi_keys().await.unwrap_or_default();
    *state.yunyi_keys.write().await = yunyi_keys.clone();
    let yunyi_key_previews = yunyi_keys.iter().map(|k| mask_key(k)).collect();

    // 异步应用设置：避免桌面小组件长时间运行后偶发卡住，导致前端按钮一直处于 loading 状态
    let app_for_apply = app.clone();
    tauri::async_runtime::spawn(async move {
        let state = app_for_apply.state::<DesktopWidgetState>();
        let _guard = state.apply_settings_lock.lock().await;
        if let Err(e) = crate::desktop_widget_runtime::apply_settings(&app_for_apply, &*state).await
        {
            log::warn!("应用桌面小组件设置失败：{}", e);
        }
    });

    Ok(DesktopWidgetSettingsView {
        settings,
        yunyi_key_previews,
    })
}

#[tauri::command]
pub async fn desktop_widget_save_yunyi_keys(
    state: tauri::State<'_, DesktopWidgetState>,
    keys: Vec<String>,
) -> Result<Vec<String>, String> {
    let keys = save_yunyi_keys(keys).await?;
    *state.yunyi_keys.write().await = keys.clone();
    Ok(keys.iter().map(|k| mask_key(k)).collect())
}

#[tauri::command]
pub async fn desktop_widget_show(
    app: tauri::AppHandle,
    state: tauri::State<'_, DesktopWidgetState>,
) -> Result<(), String> {
    crate::desktop_widget_runtime::set_widget_visible(&app, &*state, true).await
}

#[tauri::command]
pub async fn desktop_widget_hide(
    app: tauri::AppHandle,
    state: tauri::State<'_, DesktopWidgetState>,
) -> Result<(), String> {
    crate::desktop_widget_runtime::set_widget_visible(&app, &*state, false).await
}

#[tauri::command]
pub async fn desktop_widget_toggle(
    app: tauri::AppHandle,
    state: tauri::State<'_, DesktopWidgetState>,
) -> Result<(), String> {
    let visible = state.settings.read().await.visible;
    crate::desktop_widget_runtime::set_widget_visible(&app, &*state, !visible).await
}

#[tauri::command]
pub async fn desktop_widget_list_network_adapters() -> Result<Vec<NetworkAdapterInfo>, String> {
    crate::desktop_widget_runtime::list_network_adapters()
}

#[tauri::command]
pub async fn desktop_widget_fetch_yunyi_usage_list(
    app: tauri::AppHandle,
    state: tauri::State<'_, DesktopWidgetState>,
) -> Result<YunyiUsageListView, String> {
    crate::desktop_widget_runtime::fetch_yunyi_usage_list_once(&app, &*state).await
}

#[tauri::command]
pub async fn desktop_widget_fetch_yunyi_usage(
    app: tauri::AppHandle,
    state: tauri::State<'_, DesktopWidgetState>,
) -> Result<crate::desktop_widget::YunyiUsageView, String> {
    let list = crate::desktop_widget_runtime::fetch_yunyi_usage_list_once(&app, &*state).await?;
    let mut first_error: Option<String> = None;
    for item in list.items {
        if first_error.is_none() {
            if let Some(e) = &item.error {
                if !e.message.trim().is_empty() {
                    first_error = Some(e.message.clone());
                }
            }
        }
        if let Some(usage) = item.usage {
            return Ok(usage);
        }
    }
    if let Some(msg) = first_error {
        return Err(format!("获取云驿用量失败：{}", msg));
    }
    Err("获取云驿用量失败：无可用数据".to_string())
}

#[tauri::command]
pub async fn desktop_widget_start_drag(
    app: tauri::AppHandle,
    state: tauri::State<'_, DesktopWidgetState>,
    window: tauri::Window,
) -> Result<(), String> {
    crate::desktop_widget_runtime::start_drag_widget(&app, &*state, window).await
}
