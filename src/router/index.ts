import { createRouter, createWebHistory } from "vue-router";

const routes = [
    {
        path: "/",
        name: "DesktopWidgetSettings",
        component: () => import("../views/DesktopWidgetSettings/Index.vue"),
    },
    {
        path: "/desktop-widget",
        name: "DesktopWidget",
        component: () => import("../views/DesktopWidget/Index.vue"),
    },
    {
        path: "/:pathMatch(.*)*",
        redirect: "/",
    },
];

const router = createRouter({
    history: createWebHistory(),
    routes,
});

export default router;
