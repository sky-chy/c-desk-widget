import {
  defineConfig,
  presetUno,
  presetAttributify,
  transformerDirectives,
  transformerVariantGroup,
} from "unocss";

export default defineConfig({
  // 预设
  presets: [
    presetUno(), // 默认预设，包含 Tailwind 兼容
    presetAttributify(), // 属性化模式支持
  ],

  // 主题配置 - Indigo-Slate 配色方案
  theme: {
    colors: {
      // 主色调
      primary: {
        DEFAULT: "#6366f1", // Indigo-500
        light: "#818cf8", // Indigo-400
        dark: "#4f46e5", // Indigo-600
      },
      // 背景色
      sidebar: {
        DEFAULT: "#0f172a", // Slate-900
        hover: "#1e293b", // Slate-800
      },
      // 文字颜色
      text: {
        primary: "#0f172a", // Slate-900
        secondary: "#64748b", // Slate-500
        light: "#cbd5e1", // Slate-300
      },
      // 边框颜色
      border: {
        DEFAULT: "#e2e8f0", // Slate-200
        light: "#cbd5e1", // Slate-300
      },
    },
  },

  // 快捷方式
  shortcuts: {
    // 渐变文字
    "text-gradient":
      "bg-gradient-to-br from-indigo-500 to-purple-600 bg-clip-text text-transparent",
    "text-gradient-primary":
      "bg-gradient-to-br from-indigo-500 to-purple-600 bg-clip-text text-transparent",
    // 侧边栏渐变背景
    "bg-sidebar": "bg-gradient-to-b from-slate-900 to-slate-800",
    // 主内容背景
    "bg-main": "bg-slate-50",
    // 卡片样式
    "card-base": "bg-white rounded-2xl shadow-lg border border-slate-200",
    // 按钮主色
    "btn-primary": "bg-indigo-500 hover:bg-indigo-600 text-white",

    // 顶部栏（Header）科技蓝风格（浅色渐变 + 光晕 + 线条叠加）
    "header-tech":
      "relative overflow-hidden bg-[linear-gradient(135deg,_#f3f8ff_0%,_#eef5ff_55%,_#eaf2ff_100%)] before:(content-[''] absolute inset-0 pointer-events-none opacity-95 [filter:blur(0.2px)] bg-[radial-gradient(520px_180px_at_18%_35%,_rgba(99,102,241,0.18),_rgba(99,102,241,0)_60%),radial-gradient(420px_160px_at_35%_10%,_rgba(59,130,246,0.12),_rgba(59,130,246,0)_62%)]) after:(content-[''] absolute inset-0 pointer-events-none opacity-85 bg-[linear-gradient(rgba(59,130,246,0.06)_1px,transparent_1px),linear-gradient(90deg,rgba(99,102,241,0.06)_1px,transparent_1px),repeating-linear-gradient(135deg,rgba(59,130,246,0.05)_0,rgba(59,130,246,0.05)_1px,transparent_1px,transparent_28px)] [background-size:28px_28px,28px_28px,100%_100%])",
    "header-inner": "relative z-[1]",

    "main-inner": "relative z-[1]",
  },

  // 安全列表 - Element Plus 可能需要的类名
  safelist: [
    "el-menu",
    "el-menu-item",
    "el-sub-menu",
    "el-aside",
    "el-container",
    "el-header",
    "el-main",
    "el-card",
    "el-icon",
  ],

  // 转换器
  transformers: [
    transformerDirectives(), // 支持 @apply 指令
    transformerVariantGroup(), // 支持变体组
  ],

  // 规则
  rules: [
    [
      "main-tech",
      {
        position: "relative",
        isolation: "isolate",
        "background-attachment": "scroll",
        "background-image":
          "repeating-linear-gradient(135deg, rgba(59,130,246,0.035) 0, rgba(59,130,246,0.035) 1px, transparent 1px, transparent 36px), linear-gradient(rgba(59,130,246,0.05) 1px, transparent 1px), linear-gradient(90deg, rgba(99,102,241,0.05) 1px, transparent 1px), radial-gradient(820px 320px at 50% 0%, rgba(59,130,246,0.14), rgba(59,130,246,0) 60%), radial-gradient(760px 280px at 12% 20%, rgba(99,102,241,0.10), rgba(99,102,241,0) 58%), linear-gradient(180deg, #f8fafc 0%, #f2f7ff 45%, #eef5ff 100%)",
        "background-size":
          "100% 100%, 36px 36px, 36px 36px, 100% 100%, 100% 100%, 100% 100%",
        "background-repeat":
          "repeat, repeat, repeat, no-repeat, no-repeat, no-repeat",
      },
    ],
    // 自定义渐变文字规则
    [
      /^text-gradient-(.+)$/,
      ([, d]) => {
        const gradients: Record<string, string> = {
          primary: "linear-gradient(135deg, #6366f1 0%, #8b5cf6 100%)",
        };
        const gradient = gradients[d] || gradients.primary;
        return {
          background: gradient,
          "-webkit-background-clip": "text",
          "-webkit-text-fill-color": "transparent",
          "background-clip": "text",
        };
      },
    ],
  ],
});
