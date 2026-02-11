# desk-widget

一个独立的桌面小组件应用（Windows），支持：

- 系统托盘常驻
- 透明置顶小组件窗口（默认鼠标穿透，悬停按住 Ctrl/Alt 解锁交互）
- 拖拽移动并记住位置
- 本地指标（CPU / 内存 / 网络）
- 云驿用量展示（支持多个 Key 轮播）

## 开发

```bash
yarn tauri:dev
```

## 构建（MSI）

```bash
yarn tauri:build
```

构建产物默认输出在：

`src-tauri/target/release/bundle/msi/`

## 配置文件

配置文件保存在应用数据目录下，文件名为 `desk-widget.config.json`，包含：

- `desktop_widget_settings`：小组件设置
- `yunyi_api_keys`：云驿 Key 列表

> 说明：为实现最小化独立移植，当前 Key 以明文形式存储在本机配置文件中，请自行做好分发与安全约束。

