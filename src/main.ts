import { createApp } from "vue";
import App from "./App.vue";
import router from "./router";
import ElementPlus from "element-plus";
import zhCn from "element-plus/es/locale/lang/zh-cn";
import { isTauri } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";
import "element-plus/dist/index.css";
import "virtual:uno.css";
import * as ElementPlusIconsVue from "@element-plus/icons-vue";

const app = createApp(App);

// 注册所有图标
for (const [key, component] of Object.entries(ElementPlusIconsVue)) {
    app.component(key, component);
}

app.use(router);
app.use(ElementPlus, { locale: zhCn });

async function bootstrap() {
    if (isTauri()) {
        try {
            const current = getCurrentWindow();
            document.documentElement.dataset.windowLabel = current.label;
            if (current.label === "desktop-widget") {
                await router.replace("/desktop-widget");
            } else {
                await router.replace("/");
            }
        } catch {
            // 忽略：非 Tauri 环境或获取窗口信息失败
        }
    } else {
        document.documentElement.dataset.windowLabel = "browser";
    }

    app.mount("#app");
}

bootstrap();
