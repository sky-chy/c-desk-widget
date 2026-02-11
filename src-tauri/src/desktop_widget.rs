use crate::config;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
#[cfg(windows)]
use std::sync::OnceLock;
use std::time::{Duration, Instant};

#[cfg(windows)]
use tauri::WebviewWindow;

#[cfg(windows)]
use webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2CompositionController;
#[cfg(windows)]
use windows::core::{w, Interface, PCWSTR};
#[cfg(windows)]
use windows::Win32::Foundation::{
    GetLastError, COLORREF, ERROR_CLASS_ALREADY_EXISTS, HINSTANCE, HWND, LPARAM, LRESULT, POINT,
    RECT, WPARAM,
};
#[cfg(windows)]
use windows::Win32::Graphics::Dwm::{
    DwmEnableBlurBehindWindow, DwmSetWindowAttribute, DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND,
    DWM_BB_BLURREGION, DWM_BB_ENABLE, DWM_BLURBEHIND,
};
#[cfg(windows)]
use windows::Win32::Graphics::Gdi::{
    CreateCompatibleDC, CreateDIBSection, CreateRectRgn, CreateRoundRectRgn, DeleteDC,
    DeleteObject, GetDC, ReleaseDC, SelectObject, SetWindowRgn, AC_SRC_ALPHA, AC_SRC_OVER,
    BITMAPINFO, BITMAPINFOHEADER, BI_RGB, BLENDFUNCTION, DIB_RGB_COLORS, HGDIOBJ,
};
#[cfg(windows)]
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
#[cfg(windows)]
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, VK_CONTROL, VK_LMENU, VK_RMENU,
};
#[cfg(windows)]
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, GetCursorPos, GetWindowRect, IsWindow,
    RegisterClassExW, SetWindowPos, ShowWindow, UpdateLayeredWindow, HTTRANSPARENT, HWND_TOPMOST,
    SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SWP_SHOWWINDOW, SW_SHOWNOACTIVATE, ULW_ALPHA,
    WM_NCHITTEST, WNDCLASSEXW, WS_EX_LAYERED,
    WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TRANSPARENT, WS_POPUP,
};

pub const YUNYI_ME_URL: &str = "https://yunyi.cfd/user/api/v1/me";

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum DesktopWidgetStyle {
    Bar,
    Dashboard,
    Card,
}

impl Default for DesktopWidgetStyle {
    fn default() -> Self {
        Self::Bar
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum UnlockModifier {
    Ctrl,
    Alt,
    Any,
}

impl Default for UnlockModifier {
    fn default() -> Self {
        Self::Any
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum NetworkAdapterMode {
    Auto,
    Manual,
}

impl Default for NetworkAdapterMode {
    fn default() -> Self {
        Self::Auto
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct DesktopWidgetMetricsEnabled {
    pub cpu: bool,
    pub memory: bool,
    pub network: bool,
    pub yunyi: bool,
}

impl Default for DesktopWidgetMetricsEnabled {
    fn default() -> Self {
        Self {
            cpu: true,
            memory: true,
            network: true,
            yunyi: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct DesktopWidgetSettings {
    pub enabled: bool,
    pub visible: bool,
    pub style: DesktopWidgetStyle,
    pub metrics: DesktopWidgetMetricsEnabled,
    pub refresh_interval_ms: u64,
    pub yunyi_refresh_interval_ms: u64,
    pub yunyi_carousel_interval_ms: u64,
    pub unlock_modifier: UnlockModifier,
    pub auto_start_enabled: bool,
    pub auto_show_widget_on_launch: bool,
    pub network_adapter_mode: NetworkAdapterMode,
    pub network_adapter_id: Option<u32>,
    pub position_x: Option<i32>,
    pub position_y: Option<i32>,
    pub width: Option<u32>,
    pub height: Option<u32>,
}

impl Default for DesktopWidgetSettings {
    fn default() -> Self {
        Self {
            enabled: true,
            visible: false,
            style: DesktopWidgetStyle::default(),
            metrics: DesktopWidgetMetricsEnabled::default(),
            refresh_interval_ms: 1000,
            yunyi_refresh_interval_ms: 30_000,
            yunyi_carousel_interval_ms: 10_000,
            unlock_modifier: UnlockModifier::default(),
            auto_start_enabled: false,
            auto_show_widget_on_launch: false,
            network_adapter_mode: NetworkAdapterMode::default(),
            network_adapter_id: None,
            position_x: None,
            position_y: None,
            width: None,
            height: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DesktopWidgetSettingsView {
    pub settings: DesktopWidgetSettings,
    pub yunyi_key_previews: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetworkAdapterInfo {
    pub id: u32,
    pub name: String,
    pub description: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LocalMetrics {
    pub cpu_percent: f64,
    pub memory_used_percent: f64,
    pub memory_used_bytes: u64,
    pub memory_total_bytes: u64,
    pub network_up_bps: f64,
    pub network_down_bps: f64,
    pub network_adapter_id: Option<u32>,
    pub network_adapter_name: Option<String>,
    pub updated_at_ms: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct YunyiUsageView {
    pub key_preview: String,
    pub status: String,
    pub service_type: String,
    pub billing_type: String,
    pub daily_quota_dollars: f64,
    pub daily_spent_dollars: f64,
    pub daily_used_percent: f64,
    pub remaining_dollars: f64,
    pub next_reset_at: String,
    pub reset_timezone: String,
    pub total_spent_dollars: f64,
    pub request_count: f64,
    pub daily_request_count: f64,
    pub input_tokens: f64,
    pub output_tokens: f64,
    pub total_tokens: f64,
    pub activated_at: String,
    pub expires_at: String,
    pub last_used_at: String,
    pub fetched_at_ms: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct YunyiErrorPayload {
    pub message: String,
    pub at_ms: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct YunyiUsageItemView {
    pub key_preview: String,
    pub usage: Option<YunyiUsageView>,
    pub error: Option<YunyiErrorPayload>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct YunyiUsageListView {
    pub items: Vec<YunyiUsageItemView>,
    pub fetched_at_ms: i64,
}

#[derive(Default)]
pub struct DesktopWidgetState {
    pub exiting: AtomicBool,
    pub dragging: AtomicBool,
    pub apply_settings_lock: tokio::sync::Mutex<()>,
    pub widget_watchdog_last_topmost_at: Mutex<Option<Instant>>,
    pub widget_watchdog_last_style_at: Mutex<Option<Instant>>,
    pub settings: tokio::sync::RwLock<DesktopWidgetSettings>,
    pub yunyi_keys: tokio::sync::RwLock<Vec<String>>,
    pub last_cpu_sample: Mutex<Option<CpuSample>>,
    pub network_samples: Mutex<HashMap<u32, NetworkSample>>,
    pub last_yunyi_usage: tokio::sync::RwLock<Option<YunyiUsageListView>>,
    pub last_hover_state: Mutex<HoverState>,
    #[cfg(windows)]
    pub widget_frame: Mutex<Option<WidgetFrameWindow>>,
}

#[derive(Debug, Clone)]
pub struct CpuSample {
    pub idle: u64,
    pub kernel: u64,
    pub user: u64,
}

#[derive(Debug, Clone)]
pub struct NetworkSample {
    pub in_bytes: u64,
    pub out_bytes: u64,
    pub at: Instant,
    pub name: String,
    pub last_up_bps: f64,
    pub last_down_bps: f64,
    pub ema_total_bps: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HoverMode {
    ClickThrough,
    HoverHint,
    Interactive,
}

#[derive(Debug, Clone)]
pub struct HoverState {
    pub mode: HoverMode,
    pub last_inside_at: Option<Instant>,
    pub last_modifier_released_at: Option<Instant>,
}

impl Default for HoverState {
    fn default() -> Self {
        Self {
            mode: HoverMode::ClickThrough,
            last_inside_at: None,
            last_modifier_released_at: None,
        }
    }
}

pub async fn load_settings(_app: &tauri::AppHandle) -> Result<DesktopWidgetSettings, String> {
    config::load_desktop_widget_settings().await
}

pub async fn save_settings(
    _app: &tauri::AppHandle,
    settings: &DesktopWidgetSettings,
) -> Result<(), String> {
    config::save_desktop_widget_settings(settings.clone()).await
}

pub fn now_unix_millis() -> Result<i64, String> {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_err(|e| format!("获取系统时间失败：{}", e))?;
    Ok(now.as_millis() as i64)
}

pub fn mask_key(key: &str) -> String {
    let trimmed = key.trim();
    if trimmed.len() <= 8 {
        return "****".to_string();
    }
    let prefix = &trimmed[..4];
    let suffix = &trimmed[trimmed.len() - 4..];
    format!("{}****{}", prefix, suffix)
}

pub async fn load_yunyi_keys() -> Result<Vec<String>, String> {
    config::load_yunyi_api_keys().await
}

pub async fn save_yunyi_keys(keys: Vec<String>) -> Result<Vec<String>, String> {
    config::save_yunyi_api_keys(keys).await
}

pub fn mark_exiting(state: &DesktopWidgetState) {
    state.exiting.store(true, Ordering::Relaxed);
}

pub fn should_exit(state: &DesktopWidgetState) -> bool {
    state.exiting.load(Ordering::Relaxed)
}

#[cfg(windows)]
pub fn set_widget_topmost(window: &WebviewWindow) -> Result<(), String> {
    let hwnd = window
        .hwnd()
        .map_err(|e| format!("获取窗口句柄失败：{}", e))?;
    unsafe {
        SetWindowPos(
            hwnd,
            Some(HWND_TOPMOST),
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE,
        )
    }
    .map_err(|e| format!("设置窗口置顶失败：{}", e))?;
    Ok(())
}

#[cfg(windows)]
fn widget_webview_uses_composition_controller(window: &WebviewWindow) -> bool {
    let flag = std::sync::Arc::new(Mutex::new(false));
    let flag_clone = flag.clone();
    if let Err(e) = window.with_webview(move |platform_webview| {
        let uses = platform_webview
            .controller()
            .cast::<ICoreWebView2CompositionController>()
            .is_ok();
        if let Ok(mut guard) = flag_clone.lock() {
            *guard = uses;
        }
    }) {
        log::warn!("读取 WebView2 组合控制器失败：{}", e);
    }
    flag.lock().map(|v| *v).unwrap_or(false)
}

#[cfg(windows)]
pub fn apply_widget_round_corners(
    window: &WebviewWindow,
    width_px: i32,
    height_px: i32,
    radius_px: i32,
) -> Result<(), String> {
    let radius_px = radius_px.max(0);
    if radius_px <= 0 {
        return Ok(());
    }

    let hwnd = window
        .hwnd()
        .map_err(|e| format!("获取窗口句柄失败：{}", e))?;

    // 优先使用 Windows DWM 的圆角（通常具备更好的抗锯齿效果）；失败再回退到 SetWindowRgn。
    // 说明：DWM 圆角偏向系统样式，无法精确指定像素半径。
    unsafe {
        let preference = DWMWCP_ROUND;
        if DwmSetWindowAttribute(
            hwnd,
            DWMWA_WINDOW_CORNER_PREFERENCE,
            &preference as *const _ as *const _,
            std::mem::size_of_val(&preference) as u32,
        )
        .is_ok()
        {
            // 清理旧的 region（如果有），避免 region 仍然导致边缘锯齿。
            let _ = SetWindowRgn(hwnd, None, true);
            return Ok(());
        }
    }

    // Win10 场景：如果底层 WebView2 使用 Composition Controller + DirectComposition 裁剪，
    // 则不应再使用 SetWindowRgn（二值裁剪会引入锯齿）。此时清理旧 region 并直接返回。
    if widget_webview_uses_composition_controller(window) {
        unsafe {
            let _ = SetWindowRgn(hwnd, None, true);
        }
        return Ok(());
    }

    let width = width_px;
    let height = height_px;
    if width <= 0 || height <= 0 {
        return Ok(());
    }

    let max_radius = (width.min(height) / 2).max(1);
    let radius_px = radius_px.min(max_radius);
    let ellipse = radius_px * 2;
    unsafe {
        let region = CreateRoundRectRgn(0, 0, width + 1, height + 1, ellipse, ellipse);
        if region.is_invalid() {
            return Err("创建圆角区域失败".to_string());
        }

        // 成功后系统会接管 region 的生命周期；失败才需要手动 DeleteObject
        let result = SetWindowRgn(hwnd, Some(region), true);
        if result == 0 {
            let _ = DeleteObject(HGDIOBJ(region.0));
            return Err("设置圆角窗口失败".to_string());
        }
    }

    Ok(())
}

#[cfg(windows)]
pub fn apply_widget_transparency(window: &WebviewWindow) -> Result<(), String> {
    let hwnd = window
        .hwnd()
        .map_err(|e| format!("获取窗口句柄失败：{}", e))?;

    unsafe {
        // 复用 tao/winit 的做法：通过 DwmEnableBlurBehindWindow + 空 Region，让窗口背景变为透明
        let region = CreateRectRgn(0, 0, -1, -1);
        if region.is_invalid() {
            return Err("创建透明区域失败".to_string());
        }

        let bb = DWM_BLURBEHIND {
            dwFlags: DWM_BB_ENABLE | DWM_BB_BLURREGION,
            fEnable: true.into(),
            hRgnBlur: region,
            fTransitionOnMaximized: false.into(),
        };

        let result = DwmEnableBlurBehindWindow(hwnd, &bb);
        let _ = DeleteObject(HGDIOBJ(region.0));

        result.map_err(|e| format!("启用透明窗口失败：{}", e))?;
    }

    Ok(())
}

#[cfg(windows)]
pub fn cursor_inside_window(window: &WebviewWindow) -> Result<bool, String> {
    let hwnd = window
        .hwnd()
        .map_err(|e| format!("获取窗口句柄失败：{}", e))?;
    let mut rect = RECT::default();
    unsafe { GetWindowRect(hwnd, &mut rect) }.map_err(|e| format!("获取窗口矩形失败：{}", e))?;

    let mut point = POINT::default();
    unsafe { GetCursorPos(&mut point) }.map_err(|e| format!("获取鼠标位置失败：{}", e))?;

    Ok(point.x >= rect.left
        && point.x <= rect.right
        && point.y >= rect.top
        && point.y <= rect.bottom)
}

#[cfg(windows)]
pub fn modifier_pressed(modifier: UnlockModifier) -> bool {
    unsafe {
        match modifier {
            UnlockModifier::Ctrl => (GetAsyncKeyState(VK_CONTROL.0 as i32) as u16 & 0x8000) != 0,
            UnlockModifier::Alt => {
                (GetAsyncKeyState(VK_LMENU.0 as i32) as u16 & 0x8000) != 0
                    || (GetAsyncKeyState(VK_RMENU.0 as i32) as u16 & 0x8000) != 0
            }
            UnlockModifier::Any => {
                (GetAsyncKeyState(VK_CONTROL.0 as i32) as u16 & 0x8000) != 0
                    || (GetAsyncKeyState(VK_LMENU.0 as i32) as u16 & 0x8000) != 0
                    || (GetAsyncKeyState(VK_RMENU.0 as i32) as u16 & 0x8000) != 0
            }
        }
    }
}

pub fn hover_inside_grace() -> Duration {
    Duration::from_millis(600)
}

pub fn hover_modifier_grace() -> Duration {
    Duration::from_millis(300)
}

#[cfg(windows)]
static WIDGET_FRAME_CLASS_REGISTERED: OnceLock<Result<(), String>> = OnceLock::new();

#[cfg(windows)]
fn ensure_widget_frame_class_registered() -> Result<(), String> {
    WIDGET_FRAME_CLASS_REGISTERED
        .get_or_init(|| unsafe {
            let module =
                GetModuleHandleW(PCWSTR::null()).map_err(|e| format!("获取模块句柄失败：{}", e))?;
            let class = WNDCLASSEXW {
                cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
                style: windows::Win32::UI::WindowsAndMessaging::WNDCLASS_STYLES(0),
                lpfnWndProc: Some(widget_frame_wndproc),
                cbClsExtra: 0,
                cbWndExtra: 0,
                hInstance: HINSTANCE(module.0),
                hIcon: Default::default(),
                hCursor: Default::default(),
                hbrBackground: Default::default(),
                lpszMenuName: PCWSTR::null(),
                lpszClassName: w!("chy_desktop_widget_frame"),
                hIconSm: Default::default(),
            };

            let atom = RegisterClassExW(&class);
            if atom == 0 {
                let last = GetLastError();
                if last != ERROR_CLASS_ALREADY_EXISTS {
                    return Err(format!("注册小组件覆盖层窗口类失败：{:?}", last));
                }
            }
            Ok(())
        })
        .clone()
}

#[cfg(windows)]
extern "system" fn widget_frame_wndproc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_NCHITTEST => LRESULT(HTTRANSPARENT as isize),
        _ => unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) },
    }
}

#[cfg(windows)]
#[derive(Debug)]
pub struct WidgetFrameWindow {
    hwnd: isize,
    last_frame_w: i32,
    last_frame_h: i32,
    last_content_w: i32,
    last_content_h: i32,
    last_radius_px: i32,
    last_shadow_outset_px: i32,
    last_border_px: i32,
}

#[cfg(windows)]
impl WidgetFrameWindow {
    #[inline]
    fn hwnd(&self) -> HWND {
        HWND(self.hwnd as *mut core::ffi::c_void)
    }

    fn create() -> Result<Self, String> {
        ensure_widget_frame_class_registered()?;

        let module = unsafe {
            GetModuleHandleW(PCWSTR::null()).map_err(|e| format!("获取模块句柄失败：{}", e))?
        };

        let hwnd = unsafe {
            CreateWindowExW(
                WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW,
                w!("chy_desktop_widget_frame"),
                w!(""),
                WS_POPUP,
                0,
                0,
                0,
                0,
                None,
                None,
                Some(HINSTANCE(module.0)),
                None,
            )
            .map_err(|e| format!("创建小组件覆盖层窗口失败：{}", e))?
        };

        // 不激活显示，避免抢焦点
        unsafe {
            let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
        }

        Ok(Self {
            hwnd: hwnd.0 as isize,
            last_frame_w: 0,
            last_frame_h: 0,
            last_content_w: 0,
            last_content_h: 0,
            last_radius_px: -1,
            last_shadow_outset_px: -1,
            last_border_px: -1,
        })
    }

    fn update(
        &mut self,
        widget_rect: RECT,
        content_w: i32,
        content_h: i32,
        radius_px: i32,
        shadow_outset_px: i32,
        border_px: i32,
    ) -> Result<(), String> {
        let content_w = content_w.max(1);
        let content_h = content_h.max(1);
        let shadow_outset_px = shadow_outset_px.max(0);
        let border_px = border_px.max(0);

        let frame_w = content_w.saturating_add(shadow_outset_px.saturating_mul(2));
        let frame_h = content_h.saturating_add(shadow_outset_px.saturating_mul(2));
        let x = widget_rect.left.saturating_sub(shadow_outset_px);
        let y = widget_rect.top.saturating_sub(shadow_outset_px);

        unsafe {
            SetWindowPos(
                self.hwnd(),
                Some(HWND_TOPMOST),
                x,
                y,
                frame_w,
                frame_h,
                SWP_NOACTIVATE | SWP_SHOWWINDOW,
            )
        }
        .map_err(|e| format!("更新覆盖层窗口位置失败：{}", e))?;

        let need_redraw = self.last_frame_w != frame_w
            || self.last_frame_h != frame_h
            || self.last_content_w != content_w
            || self.last_content_h != content_h
            || self.last_radius_px != radius_px
            || self.last_shadow_outset_px != shadow_outset_px
            || self.last_border_px != border_px;

        if need_redraw {
            self.redraw(
                frame_w,
                frame_h,
                content_w,
                content_h,
                radius_px,
                shadow_outset_px,
                border_px,
            )?;
            self.last_frame_w = frame_w;
            self.last_frame_h = frame_h;
            self.last_content_w = content_w;
            self.last_content_h = content_h;
            self.last_radius_px = radius_px;
            self.last_shadow_outset_px = shadow_outset_px;
            self.last_border_px = border_px;
        }

        Ok(())
    }

    fn redraw(
        &self,
        frame_w: i32,
        frame_h: i32,
        content_w: i32,
        content_h: i32,
        radius_px: i32,
        shadow_outset_px: i32,
        border_px: i32,
    ) -> Result<(), String> {
        let frame_w = frame_w.max(1);
        let frame_h = frame_h.max(1);

        // 透明分层窗口要求预乘 Alpha（PBGRA）
        let screen_dc = unsafe { GetDC(None) };
        if screen_dc.is_invalid() {
            return Err("获取屏幕 DC 失败".to_string());
        }

        let mem_dc = unsafe { CreateCompatibleDC(Some(screen_dc)) };
        if mem_dc.is_invalid() {
            unsafe {
                let _ = ReleaseDC(None, screen_dc);
            }
            return Err("创建内存 DC 失败".to_string());
        }

        let mut bits: *mut core::ffi::c_void = std::ptr::null_mut();
        let bmi = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: frame_w,
                biHeight: -frame_h, // top-down
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                biSizeImage: 0,
                biXPelsPerMeter: 0,
                biYPelsPerMeter: 0,
                biClrUsed: 0,
                biClrImportant: 0,
            },
            bmiColors: [Default::default(); 1],
        };

        let dib = unsafe {
            CreateDIBSection(Some(screen_dc), &bmi, DIB_RGB_COLORS, &mut bits, None, 0)
                .map_err(|e| format!("创建 DIB 失败：{}", e))?
        };
        if dib.is_invalid() || bits.is_null() {
            unsafe {
                let _ = DeleteDC(mem_dc);
                let _ = ReleaseDC(None, screen_dc);
            }
            return Err("创建 DIB 失败".to_string());
        }

        let old = unsafe { SelectObject(mem_dc, HGDIOBJ(dib.0)) };

        unsafe {
            let pixel_count = (frame_w as usize).saturating_mul(frame_h as usize);
            let buf = std::slice::from_raw_parts_mut(bits as *mut u32, pixel_count);
            render_frame_pixels(
                buf,
                frame_w,
                frame_h,
                content_w,
                content_h,
                radius_px,
                shadow_outset_px,
                border_px,
            );
        }

        let pt_src = POINT { x: 0, y: 0 };
        let blend = BLENDFUNCTION {
            BlendOp: AC_SRC_OVER as u8,
            BlendFlags: 0,
            SourceConstantAlpha: 255,
            AlphaFormat: AC_SRC_ALPHA as u8,
        };

        let result = unsafe {
            UpdateLayeredWindow(
                self.hwnd(),
                Some(screen_dc),
                None,
                None,
                Some(mem_dc),
                Some(&pt_src),
                COLORREF(0),
                Some(&blend),
                ULW_ALPHA,
            )
        };

        unsafe {
            let _ = SelectObject(mem_dc, old);
            let _ = DeleteObject(HGDIOBJ(dib.0));
            let _ = DeleteDC(mem_dc);
            let _ = ReleaseDC(None, screen_dc);
        }

        result.map_err(|e| format!("更新覆盖层像素失败：{}", e))
    }

}

#[cfg(windows)]
impl Drop for WidgetFrameWindow {
    fn drop(&mut self) {
        unsafe {
            let hwnd = self.hwnd();
            if IsWindow(Some(hwnd)).as_bool() {
                let _ = DestroyWindow(hwnd);
            }
        }
    }
}

#[cfg(windows)]
fn smoothstep(edge0: f32, edge1: f32, x: f32) -> f32 {
    let t = ((x - edge0) / (edge1 - edge0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

#[cfg(windows)]
fn signed_distance_rounded_rect(px: f32, py: f32, w: f32, h: f32, r: f32) -> f32 {
    // 基于 SDF 的圆角矩形距离场：边界为 0，外侧为正，内侧为负
    let hw = (w * 0.5).max(0.0);
    let hh = (h * 0.5).max(0.0);
    let r = r.max(0.0).min(hw.min(hh));
    let bx = hw - r;
    let by = hh - r;

    let qx = px.abs() - bx;
    let qy = py.abs() - by;
    let ox = qx.max(0.0);
    let oy = qy.max(0.0);
    let outside = (ox * ox + oy * oy).sqrt();
    let inside = qx.max(qy).min(0.0);
    outside + inside - r
}

#[cfg(windows)]
fn render_frame_pixels(
    buf: &mut [u32],
    frame_w: i32,
    frame_h: i32,
    content_w: i32,
    content_h: i32,
    radius_px: i32,
    shadow_outset_px: i32,
    border_px: i32,
) {
    let fw = frame_w as usize;
    let fh = frame_h as usize;
    if fw == 0 || fh == 0 {
        return;
    }

    let content_w = content_w.max(1) as f32;
    let content_h = content_h.max(1) as f32;
    let r = (radius_px.max(0) as f32).min(content_w.min(content_h) * 0.5);

    let outset = shadow_outset_px.max(0) as f32;
    let border = border_px.max(0) as f32;

    // 视觉参数：尽量贴近原 CSS（border-slate-200/80、rgba(15,23,42,0.18)）
    let border_rgb = (226.0 / 255.0, 232.0 / 255.0, 240.0 / 255.0);
    let border_base_a = 0.80_f32;
    let shadow_rgb = (15.0 / 255.0, 23.0 / 255.0, 42.0 / 255.0);
    let shadow_base_a = 0.18_f32;

    let aa = 1.0_f32;
    let sigma = (outset.max(1.0)) * 0.5;
    let fade_end = outset.max(1.0);

    let rect_left = outset;
    let rect_top = outset;
    let rect_cx = rect_left + content_w * 0.5;
    let rect_cy = rect_top + content_h * 0.5;

    for y in 0..fh {
        let fy = y as f32 + 0.5;
        for x in 0..fw {
            let fx = x as f32 + 0.5;
            let px = fx - rect_cx;
            let py = fy - rect_cy;
            let sd = signed_distance_rounded_rect(px, py, content_w, content_h, r);

            // 只绘制“外侧”的外边框与外阴影，避免与半透明背景叠加导致发灰
            let mut border_mask = 0.0_f32;
            if border > 0.0 {
                let inner = smoothstep(0.0, aa, sd);
                let outer = 1.0 - smoothstep(border, border + aa, sd);
                border_mask = inner * outer;
            }

            let mut shadow_mask = 0.0_f32;
            if sd > 0.0 {
                let t = sd / sigma;
                let gaussian = (-t * t).exp();
                let fade = 1.0 - smoothstep(fade_end - aa, fade_end, sd);
                shadow_mask = gaussian * fade;
            }

            let border_a = (border_mask * border_base_a).clamp(0.0, 1.0);
            let shadow_a = (shadow_mask * shadow_base_a * (1.0 - border_a)).clamp(0.0, 1.0);

            let out_a = (border_a + shadow_a).clamp(0.0, 1.0);
            let pr = border_rgb.0 * border_a + shadow_rgb.0 * shadow_a;
            let pg = border_rgb.1 * border_a + shadow_rgb.1 * shadow_a;
            let pb = border_rgb.2 * border_a + shadow_rgb.2 * shadow_a;

            let a8 = (out_a * 255.0).round().clamp(0.0, 255.0) as u32;
            let r8 = (pr * 255.0).round().clamp(0.0, 255.0) as u32;
            let g8 = (pg * 255.0).round().clamp(0.0, 255.0) as u32;
            let b8 = (pb * 255.0).round().clamp(0.0, 255.0) as u32;

            buf[y * fw + x] = (a8 << 24) | (r8 << 16) | (g8 << 8) | b8;
        }
    }
}

#[cfg(windows)]
pub fn update_widget_frame_window(
    state: &DesktopWidgetState,
    window: &WebviewWindow,
    scale_factor: f64,
    radius_px: i32,
) -> Result<(), String> {
    let hwnd = window
        .hwnd()
        .map_err(|e| format!("获取窗口句柄失败：{}", e))?;

    let mut rect = RECT::default();
    unsafe { GetWindowRect(hwnd, &mut rect) }.map_err(|e| format!("获取窗口矩形失败：{}", e))?;

    let content_w = (rect.right - rect.left).max(1);
    let content_h = (rect.bottom - rect.top).max(1);
    let shadow_outset_px = (24.0 * scale_factor).ceil() as i32;
    let border_px = (1.0 * scale_factor).ceil() as i32;

    let mut guard = state
        .widget_frame
        .lock()
        .map_err(|_| "获取小组件覆盖层锁失败".to_string())?;
    if guard.is_none() {
        *guard = Some(WidgetFrameWindow::create()?);
    }

    if let Some(frame) = guard.as_mut() {
        frame.update(
            rect,
            content_w,
            content_h,
            radius_px,
            shadow_outset_px,
            border_px,
        )?;
    }

    Ok(())
}

#[cfg(windows)]
pub fn destroy_widget_frame_window(state: &DesktopWidgetState) {
    if let Ok(mut guard) = state.widget_frame.lock() {
        if let Some(frame) = guard.take() {
            drop(frame);
        }
    }
}
