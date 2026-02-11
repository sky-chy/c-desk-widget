mod commands;
mod config;
mod desktop_widget;
mod desktop_widget_runtime;

use commands::desktop_widget as desktop_widget_cmd;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();

    tauri::Builder::default()
        .manage(desktop_widget::DesktopWidgetState::default())
        .setup(|app| {
            config::init(app.handle()).map_err(|e| anyhow::anyhow!("初始化配置失败：{}", e))?;
            desktop_widget_runtime::init(app.handle())
                .map_err(|e| anyhow::anyhow!("初始化桌面小组件失败：{}", e))?;
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            desktop_widget_cmd::desktop_widget_load_settings,
            desktop_widget_cmd::desktop_widget_save_settings,
            desktop_widget_cmd::desktop_widget_save_yunyi_keys,
            desktop_widget_cmd::desktop_widget_show,
            desktop_widget_cmd::desktop_widget_hide,
            desktop_widget_cmd::desktop_widget_toggle,
            desktop_widget_cmd::desktop_widget_list_network_adapters,
            desktop_widget_cmd::desktop_widget_fetch_yunyi_usage,
            desktop_widget_cmd::desktop_widget_fetch_yunyi_usage_list,
            desktop_widget_cmd::desktop_widget_start_drag,
        ])
        .run(tauri::generate_context!())
        .expect("运行 Tauri 应用失败");
}
