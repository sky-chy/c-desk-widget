<template>
    <div id="app" class="w-full h-screen overflow-y-auto">
        <router-view />
    </div>
</template>

<script setup lang="ts">
// 应用根组件
</script>

<style>
/* UnoCSS preset-uno 已包含 reset 样式 */
/* 保留必要的全局样式 */
body {
    margin: 0;
    padding: 0;
    font-family:
        -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, "Helvetica Neue",
        Arial, sans-serif;
    -webkit-font-smoothing: antialiased;
    -moz-osx-font-smoothing: grayscale;
    background: #f8fafc;
}

html,
body,
#app {
    height: 100%;
    background: #f8fafc;
}

/* 小组件窗口保持透明（由小组件自身的半透明面板负责视觉效果） */
html[data-window-label="desktop-widget"] body,
html[data-window-label="desktop-widget"] #app {
    background: transparent;
    overflow: hidden;
}
</style>
