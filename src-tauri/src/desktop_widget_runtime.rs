use crate::desktop_widget::{
    mark_exiting, mask_key, now_unix_millis, save_settings, should_exit, DesktopWidgetSettings,
    DesktopWidgetState, LocalMetrics, NetworkAdapterInfo, YunyiErrorPayload, YunyiUsageItemView,
    YunyiUsageListView, YunyiUsageView, YUNYI_ME_URL,
};
use serde::Deserialize;
use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};
use tauri::Emitter;
use tauri::Manager;

#[cfg(windows)]
use tauri::{LogicalSize, PhysicalPosition, Position, Size, WebviewUrl, WebviewWindowBuilder};

#[cfg(windows)]
use windows::Win32::NetworkManagement::IpHelper::{FreeMibTable, GetIfTable2, MIB_IF_TABLE2};

#[cfg(windows)]
use windows::Win32::Foundation::POINT;
#[cfg(windows)]
use windows::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_LBUTTON};
#[cfg(windows)]
use windows::Win32::UI::WindowsAndMessaging::{
    GetCursorPos, IsIconic, IsWindowVisible, ShowWindow, SW_SHOWNOACTIVATE,
};

#[cfg(windows)]
use winreg::enums::HKEY_CURRENT_USER;
#[cfg(windows)]
use winreg::RegKey;

const TRAY_ID: &str = "desk-widget-tray";

const TRAY_MENU_TOGGLE_WIDGET: &str = "tray_toggle_widget";
const TRAY_MENU_SHOW_MAIN: &str = "tray_show_main";
const TRAY_MENU_QUIT: &str = "tray_quit";

const AUTOSTART_REG_PATH: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";
const AUTOSTART_VALUE_NAME: &str = "desk-widget";

pub fn init(app: &tauri::AppHandle) -> Result<(), String> {
    let state = app.state::<DesktopWidgetState>();

    // 初始化内存状态（避免必须先打开配置页才能生效）
    let settings = tauri::async_runtime::block_on(crate::desktop_widget::load_settings(app))?;
    tauri::async_runtime::block_on(async {
        *state.settings.write().await = settings.clone();
        *state.yunyi_keys.write().await = crate::desktop_widget::load_yunyi_keys().await?;
        Ok::<(), String>(())
    })?;

    // 自启动
    apply_autostart_from_state(app)?;

    // 托盘与常驻
    init_tray(app)?;
    init_main_window_close_behavior(app)?;

    // 启动后自动显示：显示小组件并隐藏主窗口
    let current_settings = tauri::async_runtime::block_on(state.settings.read()).clone();
    if current_settings.enabled && current_settings.auto_show_widget_on_launch {
        tauri::async_runtime::block_on(set_widget_visible(app, &state, true))?;
        if let Some(main) = app.get_webview_window("main") {
            let _ = main.hide();
        }
    } else if current_settings.enabled && current_settings.visible {
        tauri::async_runtime::block_on(set_widget_visible(app, &state, true))?;
    }

    start_background_tasks(app);
    Ok(())
}

pub async fn apply_settings(
    app: &tauri::AppHandle,
    state: &DesktopWidgetState,
) -> Result<(), String> {
    let settings = state.settings.read().await.clone();

    // 在 async 上下文中避免使用 block_on 读取状态，直接基于当前 settings 应用自启动开关
    set_autostart_enabled(settings.auto_start_enabled)?;
    if !settings.enabled {
        set_widget_visible(app, state, false).await?;
        return Ok(());
    }

    set_widget_visible(app, state, settings.visible).await?;
    Ok(())
}

pub async fn set_widget_visible(
    app: &tauri::AppHandle,
    state: &DesktopWidgetState,
    visible: bool,
) -> Result<(), String> {
    let mut settings = state.settings.read().await.clone();
    settings.visible = visible;
    *state.settings.write().await = settings.clone();
    save_settings(app, &settings).await?;

    #[cfg(windows)]
    {
        if visible {
            let window = get_or_create_widget_window(app, &settings)?;
            let _ = apply_widget_window_style(&window, &settings, state);
            let _ = window.show();
            let _ = window.set_focus();
            let _ = window.set_always_on_top(true);
            let _ = window.set_ignore_cursor_events(true);
            let _ = crate::desktop_widget::set_widget_topmost(&window);
            emit_widget_settings(app).await;
            emit_hover_mode(&window, crate::desktop_widget::HoverMode::ClickThrough);
        } else if let Some(window) = app.get_webview_window("desktop-widget") {
            state.dragging.store(false, Ordering::Relaxed);
            let _ = window.hide();
            crate::desktop_widget::destroy_widget_frame_window(state);
        }
    }

    Ok(())
}

#[cfg(windows)]
fn get_or_create_widget_window(
    app: &tauri::AppHandle,
    settings: &DesktopWidgetSettings,
) -> Result<tauri::WebviewWindow, String> {
    if let Some(window) = app.get_webview_window("desktop-widget") {
        return Ok(window);
    }

    let (width, height) = widget_size(settings);

    let window =
        WebviewWindowBuilder::new(app, "desktop-widget", WebviewUrl::App("index.html".into()))
            .title("")
            .decorations(false)
            .transparent(true)
            .always_on_top(true)
            .skip_taskbar(true)
            .shadow(false)
            .resizable(false)
            .inner_size(width, height)
            .visible(false)
            .build()
            .map_err(|e| format!("创建小组件窗口失败：{}", e))?;

    let _ = window.set_ignore_cursor_events(true);
    let _ = crate::desktop_widget::set_widget_topmost(&window);
    Ok(window)
}

#[cfg(windows)]
fn widget_size(settings: &DesktopWidgetSettings) -> (f64, f64) {
    let (default_width, default_height) = match settings.style {
        crate::desktop_widget::DesktopWidgetStyle::Bar => {
            let has_extra =
                settings.metrics.cpu || settings.metrics.memory || settings.metrics.network;
            if has_extra {
                (420.0, 158.0)
            } else {
                (420.0, 118.0)
            }
        }
        crate::desktop_widget::DesktopWidgetStyle::Dashboard => (480.0, 280.0),
        crate::desktop_widget::DesktopWidgetStyle::Card => (440.0, 260.0),
    };

    let width = settings
        .width
        .map(|v| v as f64)
        .unwrap_or(default_width)
        .max(default_width)
        .max(240.0);
    let height = settings
        .height
        .map(|v| v as f64)
        .unwrap_or(default_height)
        .max(default_height)
        .max(56.0);

    (width, height)
}

#[cfg(windows)]
fn apply_widget_window_style(
    window: &tauri::WebviewWindow,
    settings: &DesktopWidgetSettings,
    state: &DesktopWidgetState,
) -> Result<(), String> {
    let (width, height) = widget_size(settings);

    let _ = window.set_shadow(false);

    let logical_width = width.round().max(1.0);
    let logical_height = height.round().max(1.0);
    let _ = window.set_size(Size::Logical(LogicalSize {
        width: logical_width,
        height: logical_height,
    }));

    match (settings.position_x, settings.position_y) {
        (Some(x), Some(y)) => {
            let _ = window.set_position(Position::Physical(PhysicalPosition { x, y }));
        }
        _ => {}
    }

    let scale_factor = window.scale_factor().unwrap_or(1.0);
    let physical_width = (logical_width * scale_factor).round().max(1.0) as i32;
    let physical_height = (logical_height * scale_factor).round().max(1.0) as i32;
    let radius_px = (18.0 * scale_factor).ceil() as i32;
    if let Err(e) = crate::desktop_widget::apply_widget_round_corners(
        window,
        physical_width,
        physical_height,
        radius_px,
    ) {
        log::warn!("应用小组件圆角窗口失败：{}", e);
    }
    if let Err(e) = crate::desktop_widget::apply_widget_transparency(window) {
        log::warn!("应用小组件透明窗口失败：{}", e);
    }
    if let Err(e) =
        crate::desktop_widget::update_widget_frame_window(state, window, scale_factor, radius_px)
    {
        log::warn!("更新小组件覆盖层失败：{}", e);
    }

    Ok(())
}

fn init_tray(app: &tauri::AppHandle) -> Result<(), String> {
    use tauri::menu::{Menu, MenuItem};
    use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};

    let tray_icon = tauri::image::Image::from_bytes(include_bytes!("../icons/icon.ico"))
        .or_else(|_| tauri::image::Image::from_bytes(include_bytes!("../icons/32x32.png")))
        .ok();

    let menu = Menu::with_items(
        app,
        &[
            &MenuItem::with_id(app, TRAY_MENU_SHOW_MAIN, "打开设置", true, None::<&str>)
                .map_err(|e| format!("创建托盘菜单失败：{}", e))?,
            &MenuItem::with_id(
                app,
                TRAY_MENU_TOGGLE_WIDGET,
                "打开/隐藏小组件",
                true,
                None::<&str>,
            )
            .map_err(|e| format!("创建托盘菜单失败：{}", e))?,
            &MenuItem::with_id(app, TRAY_MENU_QUIT, "退出", true, None::<&str>)
                .map_err(|e| format!("创建托盘菜单失败：{}", e))?,
        ],
    )
    .map_err(|e| format!("创建托盘菜单失败：{}", e))?;

    let mut builder = TrayIconBuilder::with_id(TRAY_ID)
        .tooltip("desk-widget")
        .menu(&menu)
        // 单击托盘图标：显示主窗口；菜单仅在右键显示
        .show_menu_on_left_click(false)
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                if let Some(main) = tray.app_handle().get_webview_window("main") {
                    let _ = main.show();
                    let _ = main.unminimize();
                    let _ = main.set_focus();
                }
            }
        });

    if let Some(icon) = tray_icon {
        builder = builder.icon(icon);
    } else {
        log::warn!("加载托盘图标失败：将使用默认/空图标");
    }

    builder
        .on_menu_event(move |app, event| {
            let id = event.id().as_ref();
            match id {
                TRAY_MENU_TOGGLE_WIDGET => {
                    let app = app.clone();
                    tauri::async_runtime::spawn(async move {
                        let state = app.state::<DesktopWidgetState>();
                        let visible = state.settings.read().await.visible;
                        let _ = set_widget_visible(&app, &state, !visible).await;
                    });
                }
                TRAY_MENU_SHOW_MAIN => {
                    if let Some(main) = app.get_webview_window("main") {
                        let _ = main.show();
                        let _ = main.set_focus();
                    }
                }
                TRAY_MENU_QUIT => {
                    let state = app.state::<DesktopWidgetState>();
                    mark_exiting(&state);
                    app.exit(0);
                }
                _ => {}
            }
        })
        .build(app)
        .map_err(|e| format!("创建托盘图标失败：{}", e))?;

    Ok(())
}

fn init_main_window_close_behavior(app: &tauri::AppHandle) -> Result<(), String> {
    let app_handle = app.clone();
    let main = app
        .get_webview_window("main")
        .ok_or_else(|| "未找到主窗口".to_string())?;
    let main_for_event = main.clone();

    main.on_window_event(move |event| {
        if let tauri::WindowEvent::CloseRequested { api, .. } = event {
            let state = app_handle.state::<DesktopWidgetState>();
            if should_exit(&state) {
                return;
            }
            api.prevent_close();
            let _ = main_for_event.hide();
        }
    });

    Ok(())
}

fn apply_autostart_from_state(app: &tauri::AppHandle) -> Result<(), String> {
    let state = app.state::<DesktopWidgetState>();
    let enabled = tauri::async_runtime::block_on(state.settings.read()).auto_start_enabled;
    set_autostart_enabled(enabled)
}

#[cfg(windows)]
fn set_autostart_enabled(enabled: bool) -> Result<(), String> {
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let (key, _) = hkcu
        .create_subkey(AUTOSTART_REG_PATH)
        .map_err(|e| format!("打开启动项注册表失败：{}", e))?;

    if enabled {
        let exe = std::env::current_exe().map_err(|e| format!("获取可执行文件路径失败：{}", e))?;
        let exe = exe.to_string_lossy().to_string();
        let value = format!("\"{}\"", exe);
        key.set_value(AUTOSTART_VALUE_NAME, &value)
            .map_err(|e| format!("写入启动项失败：{}", e))?;
    } else {
        let _ = key.delete_value(AUTOSTART_VALUE_NAME);
    }
    Ok(())
}

#[cfg(not(windows))]
fn set_autostart_enabled(_enabled: bool) -> Result<(), String> {
    Ok(())
}

pub fn start_background_tasks(app: &tauri::AppHandle) {
    #[cfg(windows)]
    {
        let app_for_hover = app.clone();
        tauri::async_runtime::spawn(async move {
            run_hover_unlock_task(app_for_hover).await;
        });

        let app_for_metrics = app.clone();
        tauri::async_runtime::spawn(async move {
            run_local_metrics_task(app_for_metrics).await;
        });

        let app_for_yunyi = app.clone();
        tauri::async_runtime::spawn(async move {
            run_yunyi_poll_task(app_for_yunyi).await;
        });
    }
}

#[cfg(windows)]
async fn run_hover_unlock_task(app: tauri::AppHandle) {
    let state = app.state::<DesktopWidgetState>();
    let mut interval = tokio::time::interval(Duration::from_millis(80));

    loop {
        interval.tick().await;

        if should_exit(&state) {
            break;
        }

        let settings = state.settings.read().await.clone();
        if !settings.enabled || !settings.visible {
            continue;
        }

        let Some(window) = app.get_webview_window("desktop-widget") else {
            continue;
        };

        let cursor_inside = crate::desktop_widget::cursor_inside_window(&window).unwrap_or(false);
        let modifier_pressed = crate::desktop_widget::modifier_pressed(settings.unlock_modifier);
        let mut dragging = state.dragging.load(Ordering::Relaxed);

        // 拖拽结束：检测鼠标左键松开，并持久化窗口位置
        if dragging && !left_button_pressed() {
            state.dragging.store(false, Ordering::Relaxed);
            dragging = false;
            let _ = persist_widget_position(&app, &state).await;
        }

        // 读写状态机（避免持锁 await）
        let (desired_mode, need_topmost, need_emit) = {
            let mut hover_state = state
                .last_hover_state
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());

            let now = Instant::now();
            if cursor_inside {
                hover_state.last_inside_at = Some(now);
            }

            let inside_effective = if cursor_inside {
                true
            } else if let Some(last_inside) = hover_state.last_inside_at {
                now.duration_since(last_inside) < crate::desktop_widget::hover_inside_grace()
            } else {
                false
            };

            let mut desired = crate::desktop_widget::HoverMode::ClickThrough;
            if dragging {
                desired = crate::desktop_widget::HoverMode::Interactive;
            } else if inside_effective && modifier_pressed {
                desired = crate::desktop_widget::HoverMode::Interactive;
            } else if inside_effective {
                desired = crate::desktop_widget::HoverMode::HoverHint;
            }

            // Ctrl/Alt 松开后，留一点宽限，避免边缘抖动导致体验变差
            if !dragging
                && desired != crate::desktop_widget::HoverMode::Interactive
                && hover_state.mode == crate::desktop_widget::HoverMode::Interactive
                && inside_effective
                && !modifier_pressed
            {
                if hover_state.last_modifier_released_at.is_none() {
                    hover_state.last_modifier_released_at = Some(now);
                }
                if let Some(released_at) = hover_state.last_modifier_released_at {
                    if now.duration_since(released_at)
                        < crate::desktop_widget::hover_modifier_grace()
                    {
                        desired = crate::desktop_widget::HoverMode::Interactive;
                    } else {
                        hover_state.last_modifier_released_at = None;
                    }
                }
            } else if modifier_pressed {
                hover_state.last_modifier_released_at = None;
            }

            let need_emit = desired != hover_state.mode;
            hover_state.mode = desired;

            let need_topmost = dragging || desired == crate::desktop_widget::HoverMode::Interactive;
            (desired, need_topmost, need_emit)
        };

        // 应用窗口穿透/交互
        let ignore_cursor = desired_mode != crate::desktop_widget::HoverMode::Interactive;
        let _ = window.set_ignore_cursor_events(ignore_cursor);

        // 拖拽时（以及进入交互态）反复补一次顶置，尽量覆盖任务栏
        if need_topmost {
            let _ = crate::desktop_widget::set_widget_topmost(&window);
        }

        if need_emit {
            emit_hover_mode(&window, desired_mode);
        }
    }
}

#[cfg(windows)]
fn left_button_pressed() -> bool {
    unsafe { (GetAsyncKeyState(VK_LBUTTON.0 as i32) as u16 & 0x8000) != 0 }
}

#[cfg(windows)]
async fn persist_widget_position(
    app: &tauri::AppHandle,
    state: &DesktopWidgetState,
) -> Result<(), String> {
    let Some(window) = app.get_webview_window("desktop-widget") else {
        return Ok(());
    };

    let pos = window
        .outer_position()
        .map_err(|e| format!("获取小组件窗口位置失败：{}", e))?;

    let mut settings = state.settings.read().await.clone();
    settings.position_x = Some(pos.x);
    settings.position_y = Some(pos.y);
    *state.settings.write().await = settings.clone();
    save_settings(app, &settings).await?;
    Ok(())
}

#[cfg(windows)]
async fn run_local_metrics_task(app: tauri::AppHandle) {
    let state = app.state::<DesktopWidgetState>();
    let mut sample_handle: Option<tokio::task::JoinHandle<Result<LocalMetrics, String>>> = None;

    loop {
        if should_exit(&state) {
            break;
        }

        let settings = state.settings.read().await.clone();
        let interval_ms = sanitize_refresh_interval_ms(settings.refresh_interval_ms);

        if settings.enabled && settings.visible {
            ensure_widget_window_healthy(&app, &state, &settings).await;
        }

        // 采样本地指标可能包含阻塞系统调用（如网卡信息），放入 blocking 线程池，避免长时间运行后偶发阻塞导致前端 invoke 卡住。
        if let Some(handle) = sample_handle.as_ref() {
            if handle.is_finished() {
                let handle = sample_handle
                    .take()
                    .expect("sample_handle 已完成但无法取出");
                match handle.await {
                    Ok(Ok(metrics)) => {
                        if settings.enabled {
                            emit_local_metrics(&app, metrics).await;
                        }
                    }
                    Ok(Err(err)) => {
                        log::warn!("采样本地指标失败：{}", err);
                    }
                    Err(err) => {
                        log::warn!("采样本地指标任务异常：{}", err);
                    }
                }
            }
        }

        if settings.enabled && sample_handle.is_none() {
            let app_for_sample = app.clone();
            let settings_for_sample = settings.clone();
            sample_handle = Some(tokio::task::spawn_blocking(move || {
                let state = app_for_sample.state::<DesktopWidgetState>();
                sample_local_metrics(&*state, &settings_for_sample)
            }));
        }

        tokio::time::sleep(Duration::from_millis(interval_ms)).await;
    }
}

#[cfg(windows)]
async fn ensure_widget_window_healthy(
    app: &tauri::AppHandle,
    state: &DesktopWidgetState,
    settings: &DesktopWidgetSettings,
) {
    if !settings.enabled || !settings.visible {
        return;
    }

    let _apply_guard = state.apply_settings_lock.lock().await;

    // 进入锁后再次读取一次，避免并发修改导致误恢复
    let settings = state.settings.read().await.clone();
    if !settings.enabled || !settings.visible {
        return;
    }

    let mut need_emit = false;

    let window = match app.get_webview_window("desktop-widget") {
        Some(window) => window,
        None => match get_or_create_widget_window(app, &settings) {
            Ok(window) => {
                need_emit = true;
                window
            }
            Err(e) => {
                log::warn!("桌面小组件窗口已丢失，尝试重建失败：{}", e);
                return;
            }
        },
    };

    // 窗口可能被系统隐藏/最小化：尝试恢复显示（不抢焦点）
    if let Ok(hwnd) = window.hwnd() {
        unsafe {
            if IsIconic(hwnd).as_bool() || !IsWindowVisible(hwnd).as_bool() {
                let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
                need_emit = true;
            }
        }
    } else {
        // 偶发无法获取 HWND 时，保守走一次 show + 样式重置，避免“看似消失”无法恢复。
        need_emit = true;
    }

    if need_emit {
        let _ = apply_widget_window_style(&window, &settings, state);
        if let Ok(hwnd) = window.hwnd() {
            unsafe {
                let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
            }
        } else {
            let _ = window.show();
        }
        let _ = window.set_always_on_top(true);
        let _ = window.set_ignore_cursor_events(true);
        let _ = crate::desktop_widget::set_widget_topmost(&window);
        emit_widget_settings(app).await;
        emit_hover_mode(&window, crate::desktop_widget::HoverMode::ClickThrough);

        if let Ok(mut guard) = state.widget_watchdog_last_topmost_at.lock() {
            *guard = Some(Instant::now());
        }
        if let Ok(mut guard) = state.widget_watchdog_last_style_at.lock() {
            *guard = Some(Instant::now());
        }
        return;
    }

    // 周期性补一次置顶，避免长时间运行后偶发被“挤下去”导致看起来消失
    const TOPMOST_REFRESH_INTERVAL: Duration = Duration::from_secs(20);
    const STYLE_REFRESH_INTERVAL: Duration = Duration::from_secs(60);
    let now = Instant::now();
    let should_refresh = state
        .widget_watchdog_last_topmost_at
        .lock()
        .ok()
        .and_then(|guard| *guard)
        .map(|last| now.duration_since(last) >= TOPMOST_REFRESH_INTERVAL)
        .unwrap_or(true);

    if should_refresh {
        let _ = window.set_always_on_top(true);
        let _ = crate::desktop_widget::set_widget_topmost(&window);
        if let Ok(mut guard) = state.widget_watchdog_last_topmost_at.lock() {
            *guard = Some(now);
        }
    }

    // 定期重刷样式：部分环境下长时间运行可能出现透明/圆角/遮罩丢失，导致“小组件看似消失”。
    // 拖拽过程中避免重刷样式，减少闪动与位置被覆盖。
    if !state.dragging.load(Ordering::Relaxed) {
        let should_refresh_style = state
            .widget_watchdog_last_style_at
            .lock()
            .ok()
            .and_then(|guard| *guard)
            .map(|last| now.duration_since(last) >= STYLE_REFRESH_INTERVAL)
            .unwrap_or(true);

        if should_refresh_style {
            let _ = apply_widget_window_style(&window, &settings, state);
            if let Ok(mut guard) = state.widget_watchdog_last_style_at.lock() {
                *guard = Some(now);
            }
        }
    }
}

#[cfg(windows)]
fn sanitize_refresh_interval_ms(value: u64) -> u64 {
    value.clamp(200, 5000)
}

#[cfg(windows)]
fn sample_local_metrics(
    state: &DesktopWidgetState,
    settings: &DesktopWidgetSettings,
) -> Result<LocalMetrics, String> {
    let cpu_percent = sample_cpu_percent(state).unwrap_or(0.0);
    let (memory_used_percent, memory_used_bytes, memory_total_bytes) = sample_memory()?;
    let (network_up_bps, network_down_bps, network_adapter_id, network_adapter_name) =
        sample_network(state, settings)?;

    Ok(LocalMetrics {
        cpu_percent,
        memory_used_percent,
        memory_used_bytes,
        memory_total_bytes,
        network_up_bps,
        network_down_bps,
        network_adapter_id,
        network_adapter_name,
        updated_at_ms: now_unix_millis().unwrap_or(0),
    })
}

#[cfg(windows)]
fn sample_cpu_percent(state: &DesktopWidgetState) -> Result<f64, String> {
    use windows::Win32::Foundation::FILETIME;
    use windows::Win32::System::Threading::GetSystemTimes;

    let mut idle = FILETIME::default();
    let mut kernel = FILETIME::default();
    let mut user = FILETIME::default();

    unsafe { GetSystemTimes(Some(&mut idle), Some(&mut kernel), Some(&mut user)) }
        .map_err(|e| format!("获取 CPU 时间失败：{}", e))?;

    let to_u64 =
        |t: FILETIME| -> u64 { ((t.dwHighDateTime as u64) << 32) | (t.dwLowDateTime as u64) };

    let sample = crate::desktop_widget::CpuSample {
        idle: to_u64(idle),
        kernel: to_u64(kernel),
        user: to_u64(user),
    };

    let mut guard = state
        .last_cpu_sample
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());

    let cpu = if let Some(prev) = guard.as_ref() {
        let idle_delta = sample.idle.saturating_sub(prev.idle);
        let kernel_delta = sample.kernel.saturating_sub(prev.kernel);
        let user_delta = sample.user.saturating_sub(prev.user);
        let total = kernel_delta.saturating_add(user_delta);
        if total == 0 {
            0.0
        } else {
            let busy = total.saturating_sub(idle_delta);
            (busy as f64) * 100.0 / (total as f64)
        }
    } else {
        0.0
    };

    *guard = Some(sample);
    Ok(cpu.clamp(0.0, 100.0))
}

#[cfg(windows)]
fn sample_memory() -> Result<(f64, u64, u64), String> {
    use windows::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};

    let mut mem = MEMORYSTATUSEX::default();
    mem.dwLength = std::mem::size_of::<MEMORYSTATUSEX>() as u32;
    unsafe { GlobalMemoryStatusEx(&mut mem) }.map_err(|e| format!("获取内存信息失败：{}", e))?;

    let total = mem.ullTotalPhys as u64;
    let avail = mem.ullAvailPhys as u64;
    let used = total.saturating_sub(avail);
    let used_percent = if total == 0 {
        0.0
    } else {
        (used as f64) * 100.0 / (total as f64)
    };

    Ok((used_percent.clamp(0.0, 100.0), used, total))
}

#[cfg(windows)]
fn sample_network(
    state: &DesktopWidgetState,
    settings: &DesktopWidgetSettings,
) -> Result<(f64, f64, Option<u32>, Option<String>), String> {
    use crate::desktop_widget::NetworkSample;
    use std::collections::HashSet;

    let mut table: *mut MIB_IF_TABLE2 = std::ptr::null_mut();
    let status = unsafe { GetIfTable2(&mut table) };
    if status.0 != 0 {
        return Err(format!("获取网卡列表失败：{}", status.0));
    }
    if table.is_null() {
        return Ok((0.0, 0.0, None, None));
    }

    let count = unsafe { (*table).NumEntries } as usize;
    let base = unsafe { (*table).Table.as_ptr() };
    let rows = unsafe { std::slice::from_raw_parts(base, count) };

    let now = Instant::now();
    let mut seen_ids = HashSet::with_capacity(rows.len());

    let mut up_by_id: Vec<(u32, f64, f64, f64, String)> = Vec::new();

    {
        let mut map = state
            .network_samples
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());

        for row in rows {
            let id = row.InterfaceIndex;
            seen_ids.insert(id);

            // 过滤：回环与非 Up 状态（尽量避免虚拟/断开网卡干扰）
            if row.Type == 24 {
                continue;
            }
            if row.OperStatus.0 != 1 {
                continue;
            }

            let name = String::from_utf16_lossy(&row.Alias);
            let name = name.trim_matches(char::from(0)).trim().to_string();
            let desc = String::from_utf16_lossy(&row.Description);
            let desc = desc.trim_matches(char::from(0)).trim().to_string();
            let display_name = if !name.is_empty() { name } else { desc.clone() };

            let in_bytes = row.InOctets;
            let out_bytes = row.OutOctets;

            let entry = map.entry(id).or_insert(NetworkSample {
                in_bytes,
                out_bytes,
                at: now,
                name: display_name.clone(),
                last_up_bps: 0.0,
                last_down_bps: 0.0,
                ema_total_bps: 0.0,
            });

            let dt = now.duration_since(entry.at).as_secs_f64().max(0.001);
            let in_delta = in_bytes.saturating_sub(entry.in_bytes);
            let out_delta = out_bytes.saturating_sub(entry.out_bytes);

            let down_bps = (in_delta as f64) * 8.0 / dt;
            let up_bps = (out_delta as f64) * 8.0 / dt;
            let total_bps = up_bps + down_bps;

            entry.in_bytes = in_bytes;
            entry.out_bytes = out_bytes;
            entry.at = now;
            entry.name = display_name.clone();
            entry.last_up_bps = up_bps;
            entry.last_down_bps = down_bps;
            entry.ema_total_bps = if entry.ema_total_bps == 0.0 {
                total_bps
            } else {
                entry.ema_total_bps * 0.7 + total_bps * 0.3
            };

            up_by_id.push((id, up_bps, down_bps, entry.ema_total_bps, display_name));
        }

        // 清理已消失的网卡
        map.retain(|id, _| seen_ids.contains(id));
    }

    unsafe { FreeMibTable(table as _) };

    let manual_id = match (settings.network_adapter_mode, settings.network_adapter_id) {
        (crate::desktop_widget::NetworkAdapterMode::Manual, Some(id)) => Some(id),
        _ => None,
    };

    if up_by_id.is_empty() {
        return Ok((0.0, 0.0, manual_id, None));
    }

    let chosen = if let Some(id) = manual_id {
        up_by_id.iter().find(|(x, _, _, _, _)| *x == id).cloned()
    } else {
        up_by_id
            .iter()
            .max_by(|a, b| a.3.partial_cmp(&b.3).unwrap_or(std::cmp::Ordering::Equal))
            .cloned()
    };

    if let Some((id, up_bps, down_bps, _ema, name)) = chosen {
        Ok((up_bps, down_bps, Some(id), Some(name)))
    } else {
        Ok((0.0, 0.0, manual_id, None))
    }
}

#[cfg(windows)]
async fn emit_local_metrics(app: &tauri::AppHandle, metrics: LocalMetrics) {
    if let Some(widget) = app.get_webview_window("desktop-widget") {
        let _ = widget.emit("desktop-widget:local-metrics", metrics.clone());
    }
    if let Some(main) = app.get_webview_window("main") {
        let _ = main.emit("desktop-widget:local-metrics", metrics);
    }
}

#[cfg(windows)]
async fn run_yunyi_poll_task(app: tauri::AppHandle) {
    let state = app.state::<DesktopWidgetState>();
    let mut last_fetch_at: Option<Instant> = None;

    loop {
        if should_exit(&state) {
            break;
        }

        let settings = state.settings.read().await.clone();
        if !settings.enabled || !settings.metrics.yunyi {
            last_fetch_at = None;
            tokio::time::sleep(Duration::from_secs(1)).await;
            continue;
        }

        let interval_ms = sanitize_yunyi_refresh_interval_ms(settings.yunyi_refresh_interval_ms);
        let interval = Duration::from_millis(interval_ms);

        let due = match last_fetch_at {
            None => true,
            Some(at) => at.elapsed() >= interval,
        };

        if due {
            match fetch_yunyi_usage_list_once(&app, &state).await {
                Ok(list) => emit_yunyi_usage_list(&app, list).await,
                Err(e) => {
                    let at_ms = now_unix_millis().unwrap_or(0);
                    let fallback = YunyiUsageListView {
                        items: vec![YunyiUsageItemView {
                            key_preview: "云驿".to_string(),
                            usage: None,
                            error: Some(YunyiErrorPayload { message: e, at_ms }),
                        }],
                        fetched_at_ms: at_ms,
                    };
                    emit_yunyi_usage_list(&app, fallback).await;
                }
            }
            last_fetch_at = Some(Instant::now());
        }

        let sleep_for = match last_fetch_at {
            None => Duration::from_millis(200),
            Some(at) => {
                let remaining = interval
                    .checked_sub(at.elapsed())
                    .unwrap_or(Duration::from_millis(0));
                let sleep = std::cmp::min(remaining, Duration::from_secs(1));
                std::cmp::max(sleep, Duration::from_millis(200))
            }
        };
        tokio::time::sleep(sleep_for).await;
    }
}

#[cfg(windows)]
fn sanitize_yunyi_refresh_interval_ms(value: u64) -> u64 {
    // 云驿接口属于外部服务：严禁设置过短刷新频率，避免对服务端造成压力甚至引发异常/宕机风险
    value.clamp(30_000, 3_600_000)
}

#[cfg(windows)]
async fn emit_yunyi_usage_list(app: &tauri::AppHandle, list: YunyiUsageListView) {
    if let Some(widget) = app.get_webview_window("desktop-widget") {
        let _ = widget.emit("desktop-widget:yunyi-usage-list", list.clone());
    }
    if let Some(main) = app.get_webview_window("main") {
        let _ = main.emit("desktop-widget:yunyi-usage-list", list);
    }
}

pub fn list_network_adapters() -> Result<Vec<NetworkAdapterInfo>, String> {
    #[cfg(not(windows))]
    {
        return Ok(vec![]);
    }

    #[cfg(windows)]
    {
        let mut table: *mut MIB_IF_TABLE2 = std::ptr::null_mut();
        let status = unsafe { GetIfTable2(&mut table) };
        if status.0 != 0 {
            return Err(format!("获取网卡列表失败：{}", status.0));
        }
        if table.is_null() {
            return Ok(vec![]);
        }

        let count = unsafe { (*table).NumEntries } as usize;
        let base = unsafe { (*table).Table.as_ptr() };
        let rows = unsafe { std::slice::from_raw_parts(base, count) };

        let mut result = Vec::with_capacity(rows.len());
        for row in rows {
            let id = row.InterfaceIndex;
            let name = String::from_utf16_lossy(&row.Alias);
            let name = name.trim_matches(char::from(0)).trim().to_string();
            let desc = String::from_utf16_lossy(&row.Description);
            let desc = desc.trim_matches(char::from(0)).trim().to_string();
            if name.is_empty() && desc.is_empty() {
                continue;
            }
            result.push(NetworkAdapterInfo {
                id,
                name: if !name.is_empty() { name } else { desc.clone() },
                description: desc,
            });
        }

        unsafe { FreeMibTable(table as _) };
        Ok(result)
    }
}

pub async fn fetch_yunyi_usage_list_once(
    _app: &tauri::AppHandle,
    state: &DesktopWidgetState,
) -> Result<YunyiUsageListView, String> {
    let keys = state.yunyi_keys.read().await.clone();
    if keys.is_empty() {
        let at_ms = now_unix_millis().unwrap_or(0);
        let list = YunyiUsageListView {
            items: vec![YunyiUsageItemView {
                key_preview: "未配置".to_string(),
                usage: None,
                error: Some(YunyiErrorPayload {
                    message: "未配置云驿 Key，请在设置页的「云驿用量 → Key 配置」中添加并保存"
                        .to_string(),
                    at_ms,
                }),
            }],
            fetched_at_ms: at_ms,
        };
        *state.last_yunyi_usage.write().await = Some(list.clone());
        return Ok(list);
    }

    let mut items = Vec::with_capacity(keys.len());
    for key in keys {
        let preview = mask_key(&key);
        let key_for_task = key.clone();
        let result =
            tauri::async_runtime::spawn_blocking(move || fetch_yunyi_usage_blocking(&key_for_task))
                .await;
        match result {
            Ok(Ok(mut usage)) => {
                if usage.key_preview.trim().is_empty() {
                    usage.key_preview = preview.clone();
                }
                items.push(YunyiUsageItemView {
                    key_preview: preview,
                    usage: Some(usage),
                    error: None,
                });
            }
            Ok(Err(e)) => {
                items.push(YunyiUsageItemView {
                    key_preview: preview,
                    usage: None,
                    error: Some(YunyiErrorPayload {
                        message: e,
                        at_ms: now_unix_millis().unwrap_or(0),
                    }),
                });
            }
            Err(e) => {
                items.push(YunyiUsageItemView {
                    key_preview: preview,
                    usage: None,
                    error: Some(YunyiErrorPayload {
                        message: format!("请求云驿接口失败：{}", e),
                        at_ms: now_unix_millis().unwrap_or(0),
                    }),
                });
            }
        }
    }

    let list = YunyiUsageListView {
        items,
        fetched_at_ms: now_unix_millis().unwrap_or(0),
    };
    *state.last_yunyi_usage.write().await = Some(list.clone());
    Ok(list)
}

#[derive(Debug, Deserialize, Default)]
#[serde(default)]
struct YunyiMeResponse {
    key_preview: String,
    status: String,
    service_type: String,
    billing_type: String,
    quota: YunyiQuota,
    usage: YunyiUsage,
    timestamps: YunyiTimestamps,
}

#[derive(Debug, Deserialize, Default)]
#[serde(default)]
struct YunyiQuota {
    #[serde(rename = "type")]
    _type: String,
    daily_quota: i64,
    daily_spent: Option<i64>,
    daily_total_spent: Option<i64>,
    daily_used: Option<f64>,
    next_reset_at: String,
    reset_timezone: String,
}

#[derive(Debug, Deserialize, Default)]
#[serde(default)]
struct YunyiUsage {
    total_spent: i64,
    daily_spent: Option<i64>,
    daily_total_spent: Option<i64>,
    request_count: i64,
    daily_request_count: i64,
    input_tokens: i64,
    output_tokens: i64,
    total_tokens: i64,
}

#[derive(Debug, Deserialize, Default)]
#[serde(default)]
struct YunyiTimestamps {
    activated_at: String,
    expires_at: String,
    last_used_at: String,
}

pub fn fetch_yunyi_usage_blocking(key: &str) -> Result<YunyiUsageView, String> {
    let key = key.trim();
    let auth = format!("Bearer {}", key);

    if yunyi_request_log_enabled() {
        log::info!("[云驿] 请求：GET {}", YUNYI_ME_URL);
        log::info!("[云驿] 请求头：authorization: Bearer {}", mask_key(key));
    }

    let response = match ureq::get(YUNYI_ME_URL).set("authorization", &auth).call() {
        Ok(resp) => resp,
        Err(ureq::Error::Status(code, resp)) => {
            let status_text = resp.status_text().to_string();
            let body = resp.into_string().unwrap_or_default();

            if yunyi_request_log_enabled() {
                log::info!("[云驿] 响应状态：{} {}", code, status_text);
                log::info!("[云驿] 响应体：{}", truncate_text_for_log(&body, 8000));
            }

            return Err(format!(
                "云驿接口返回错误状态：{} {}，响应体：{}",
                code,
                status_text,
                truncate_text_for_log(&body, 2000)
            ));
        }
        Err(e) => return Err(format!("请求云驿接口失败：{}", e)),
    };

    let status = response.status();
    let status_text = response.status_text().to_string();
    let body = response
        .into_string()
        .map_err(|e| format!("读取云驿响应失败：{}", e))?;

    if yunyi_request_log_enabled() {
        log::info!("[云驿] 响应状态：{} {}", status, status_text);
        log::info!("[云驿] 响应体：{}", truncate_text_for_log(&body, 8000));
    }

    let parsed: YunyiMeResponse = serde_json::from_str(&body).map_err(|e| {
        format!(
            "解析云驿响应失败：{}，响应体：{}",
            e,
            truncate_text_for_log(&body, 2000)
        )
    })?;

    let daily_quota_cents = parsed.quota.daily_quota;
    let daily_spent_cents = parsed
        .quota
        .daily_total_spent
        .or(parsed.quota.daily_spent)
        .or(parsed.usage.daily_total_spent)
        .or(parsed.usage.daily_spent)
        .unwrap_or(0);

    let daily_quota = daily_quota_cents as f64 / 100.0;
    let daily_spent = daily_spent_cents as f64 / 100.0;
    let remaining = ((daily_quota_cents - daily_spent_cents).max(0) as f64) / 100.0;

    let daily_used_percent = parsed.quota.daily_used.unwrap_or_else(|| {
        if daily_quota_cents <= 0 {
            0.0
        } else {
            (daily_spent_cents as f64) * 100.0 / (daily_quota_cents as f64)
        }
    });
    let daily_used_percent = daily_used_percent.clamp(0.0, 100.0);

    Ok(YunyiUsageView {
        key_preview: parsed.key_preview,
        status: parsed.status,
        service_type: parsed.service_type,
        billing_type: parsed.billing_type,
        daily_quota_dollars: daily_quota,
        daily_spent_dollars: daily_spent,
        daily_used_percent,
        remaining_dollars: remaining,
        next_reset_at: parsed.quota.next_reset_at,
        reset_timezone: parsed.quota.reset_timezone,
        total_spent_dollars: parsed.usage.total_spent as f64 / 100.0,
        request_count: parsed.usage.request_count as f64,
        daily_request_count: parsed.usage.daily_request_count as f64,
        input_tokens: parsed.usage.input_tokens as f64,
        output_tokens: parsed.usage.output_tokens as f64,
        total_tokens: parsed.usage.total_tokens as f64,
        activated_at: parsed.timestamps.activated_at,
        expires_at: parsed.timestamps.expires_at,
        last_used_at: parsed.timestamps.last_used_at,
        fetched_at_ms: now_unix_millis()?,
    })
}

fn truncate_text_for_log(text: &str, max_len: usize) -> String {
    if text.len() <= max_len {
        return text.to_string();
    }

    let mut out = text.chars().take(max_len).collect::<String>();
    out.push_str("...(已截断)");
    out
}

fn yunyi_request_log_enabled() -> bool {
    // 云驿请求/响应日志默认关闭，避免控制台刷屏与泄露敏感信息（即使已做脱敏也可能有风险）。
    // 如需临时开启，请设置环境变量：DESK_WIDGET_ENABLE_YUNYI_REQUEST_LOG=1
    std::env::var_os("DESK_WIDGET_ENABLE_YUNYI_REQUEST_LOG").is_some()
}

pub async fn start_drag_widget(
    app: &tauri::AppHandle,
    state: &DesktopWidgetState,
    window: tauri::Window,
) -> Result<(), String> {
    struct DragGuard<'a> {
        state: &'a DesktopWidgetState,
    }
    impl Drop for DragGuard<'_> {
        fn drop(&mut self) {
            self.state.dragging.store(false, Ordering::Relaxed);
        }
    }

    state.dragging.store(true, Ordering::Relaxed);
    let _drag_guard = DragGuard { state };

    let _ = window.set_always_on_top(true);
    let _ = window.set_ignore_cursor_events(false);

    #[cfg(not(windows))]
    {
        window
            .start_dragging()
            .map_err(|e| format!("开始拖拽失败：{}", e))?;
        return Ok(());
    }

    #[cfg(windows)]
    {
        let Some(widget) = app.get_webview_window("desktop-widget") else {
            return Err("未找到小组件窗口".to_string());
        };

        // 拖拽开始时补一次顶置，尽量覆盖任务栏
        let _ = crate::desktop_widget::set_widget_topmost(&widget);
        emit_hover_mode(&widget, crate::desktop_widget::HoverMode::Interactive);

        // 自定义拖拽：避免 Windows 系统拖拽时显示窗口标题/外框
        let mut start_cursor = POINT::default();
        unsafe { GetCursorPos(&mut start_cursor) }
            .map_err(|e| format!("获取鼠标位置失败：{}", e))?;

        let start_window_pos = widget
            .outer_position()
            .map_err(|e| format!("获取小组件窗口位置失败：{}", e))?;

        let offset_x = start_cursor.x - start_window_pos.x;
        let offset_y = start_cursor.y - start_window_pos.y;

        while left_button_pressed() && !should_exit(state) {
            let mut cursor = POINT::default();
            if unsafe { GetCursorPos(&mut cursor) }.is_ok() {
                let new_x = cursor.x - offset_x;
                let new_y = cursor.y - offset_y;
                let _ = widget
                    .set_position(Position::Physical(PhysicalPosition { x: new_x, y: new_y }));

                // 过程中补一次顶置，尽量覆盖任务栏
                let _ = crate::desktop_widget::set_widget_topmost(&widget);
                let scale_factor = widget.scale_factor().unwrap_or(1.0);
                let radius_px = (18.0 * scale_factor).ceil() as i32;
                let _ = crate::desktop_widget::update_widget_frame_window(
                    state,
                    &widget,
                    scale_factor,
                    radius_px,
                );
            }

            tokio::time::sleep(Duration::from_millis(16)).await;
        }

        let _ = persist_widget_position(app, state).await;
        return Ok(());
    }

    #[allow(unreachable_code)]
    Ok(())
}

async fn emit_widget_settings(app: &tauri::AppHandle) {
    let state = app.state::<DesktopWidgetState>();
    let settings = state.settings.read().await.clone();
    let keys = state.yunyi_keys.read().await.clone();
    let yunyi_key_preview = keys
        .first()
        .map(|k| mask_key(k))
        .unwrap_or_else(|| "未配置".to_string());

    if let Some(widget) = app.get_webview_window("desktop-widget") {
        let _ = widget.emit(
            "desktop-widget:settings",
            DesktopWidgetSettingsViewPayload {
                settings,
                yunyi_key_preview,
            },
        );
    }
}

#[derive(Debug, Clone, serde::Serialize)]
struct DesktopWidgetSettingsViewPayload {
    settings: DesktopWidgetSettings,
    yunyi_key_preview: String,
}

#[cfg(windows)]
fn emit_hover_mode(window: &tauri::WebviewWindow, mode: crate::desktop_widget::HoverMode) {
    let mode = match mode {
        crate::desktop_widget::HoverMode::ClickThrough => "click_through",
        crate::desktop_widget::HoverMode::HoverHint => "hover_hint",
        crate::desktop_widget::HoverMode::Interactive => "interactive",
    };

    let _ = window.emit(
        "desktop-widget:hover-mode",
        DesktopWidgetHoverModePayload {
            mode: mode.to_string(),
        },
    );
}

#[derive(Debug, Clone, serde::Serialize)]
struct DesktopWidgetHoverModePayload {
    mode: String,
}
