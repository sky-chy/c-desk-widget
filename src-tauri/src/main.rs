// Windows release 下避免额外弹出控制台窗口（不要移除）
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    desk_widget_lib::run()
}
