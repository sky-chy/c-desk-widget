<template>
    <WidgetShell
        :hover-mode="hoverMode"
        :unlock-modifier="settings.unlock_modifier"
        @drag="startDrag"
    >
        <BarWidget
            v-if="settings.style === 'bar'"
            :settings="settings"
            :local-metrics="localMetrics"
            :yunyi-usage="activeYunyiUsage"
            :yunyi-error="activeYunyiError"
            :yunyi-key-label="activeYunyiKeyLabel"
            :net-up-series="netUpSeries"
            :net-down-series="netDownSeries"
        />
        <DashboardWidget
            v-else-if="settings.style === 'dashboard'"
            :settings="settings"
            :local-metrics="localMetrics"
            :yunyi-usage="activeYunyiUsage"
            :yunyi-error="activeYunyiError"
            :yunyi-key-label="activeYunyiKeyLabel"
            :cpu-series="cpuSeries"
            :mem-series="memSeries"
            :net-up-series="netUpSeries"
            :net-down-series="netDownSeries"
        />
        <CardWidget
            v-else
            :settings="settings"
            :local-metrics="localMetrics"
            :yunyi-usage="activeYunyiUsage"
            :yunyi-error="activeYunyiError"
            :yunyi-key-label="activeYunyiKeyLabel"
            :net-up-series="netUpSeries"
            :net-down-series="netDownSeries"
        />
    </WidgetShell>
</template>

<script setup lang="ts">
import { invoke, isTauri } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { computed, onMounted, onUnmounted, ref } from "vue";
import WidgetShell from "./components/WidgetShell.vue";
import BarWidget from "./components/BarWidget.vue";
import DashboardWidget from "./components/DashboardWidget.vue";
import CardWidget from "./components/CardWidget.vue";
import type {
    DesktopWidgetSettings,
    DesktopWidgetSettingsView,
    HoverMode,
    HoverModePayload,
    LocalMetrics,
    YunyiErrorPayload,
    YunyiUsageListView,
    YunyiUsageView,
} from "./types";

const settings = ref<DesktopWidgetSettings>({
    enabled: true,
    visible: true,
    style: "bar",
    metrics: {
        cpu: true,
        memory: true,
        network: true,
        yunyi: true,
    },
    refresh_interval_ms: 1000,
    yunyi_refresh_interval_ms: 30_000,
    yunyi_carousel_interval_ms: 10_000,
    unlock_modifier: "any",
    auto_start_enabled: false,
    auto_show_widget_on_launch: false,
    network_adapter_mode: "auto",
    network_adapter_id: null,
    position_x: null,
    position_y: null,
    width: null,
    height: null,
});

const hoverMode = ref<HoverMode>("click_through");
const localMetrics = ref<LocalMetrics | null>(null);
const yunyiList = ref<YunyiUsageListView | null>(null);
const yunyiActiveIndex = ref(0);

const cpuSeries = ref<number[]>([]);
const memSeries = ref<number[]>([]);
const netUpSeries = ref<number[]>([]);
const netDownSeries = ref<number[]>([]);

function pushSeries(series: number[], value: number, limit = 36) {
    series.push(Number.isFinite(value) ? value : 0);
    if (series.length > limit) series.splice(0, series.length - limit);
}

const startDrag = async () => {
    try {
        await invoke("desktop_widget_start_drag");
    } catch (error) {
        console.error("开始拖拽失败:", error);
    }
};

const unlistenFns: UnlistenFn[] = [];
let yunyiCarouselTimer: number | null = null;

const yunyiItems = computed(() => yunyiList.value?.items ?? []);
const activeYunyiItem = computed(() => {
    const items = yunyiItems.value;
    if (!items.length) return null;
    const idx =
        ((yunyiActiveIndex.value % items.length) + items.length) % items.length;
    return items[idx];
});
const activeYunyiUsage = computed<YunyiUsageView | null>(
    () => activeYunyiItem.value?.usage ?? null,
);
const activeYunyiError = computed<YunyiErrorPayload | null>(
    () => activeYunyiItem.value?.error ?? null,
);
const activeYunyiKeyLabel = computed(() => {
    const items = yunyiItems.value;
    if (items.length <= 1) return "";
    const idx =
        ((yunyiActiveIndex.value % items.length) + items.length) % items.length;
    const preview = activeYunyiItem.value?.key_preview ?? "";
    if (!preview) return `${idx + 1}/${items.length}`;
    return `${preview} ${idx + 1}/${items.length}`;
});

function clearYunyiCarousel() {
    if (yunyiCarouselTimer == null) return;
    window.clearInterval(yunyiCarouselTimer);
    yunyiCarouselTimer = null;
}

function startYunyiCarousel() {
    clearYunyiCarousel();
    if (!settings.value.enabled) return;
    if (!settings.value.metrics.yunyi) return;
    const len = yunyiItems.value.length;
    if (len <= 1) return;

    const intervalMs = Math.max(
        1000,
        Number(settings.value.yunyi_carousel_interval_ms) || 10_000,
    );
    yunyiCarouselTimer = window.setInterval(() => {
        const currentLen = yunyiItems.value.length;
        if (currentLen <= 1) return;
        yunyiActiveIndex.value = (yunyiActiveIndex.value + 1) % currentLen;
    }, intervalMs);
}

onMounted(async () => {
    if (!isTauri()) return;

    try {
        const view = await invoke<DesktopWidgetSettingsView>(
            "desktop_widget_load_settings",
        );
        settings.value = view.settings;
    } catch {
        // 忽略：首次启动可能尚未准备好
    }

    unlistenFns.push(
        await listen<{
            settings: DesktopWidgetSettings;
            yunyi_key_preview: string;
        }>("desktop-widget:settings", (event) => {
            settings.value = event.payload.settings;
            startYunyiCarousel();
        }),
    );

    unlistenFns.push(
        await listen<HoverModePayload>("desktop-widget:hover-mode", (event) => {
            hoverMode.value = event.payload.mode;
        }),
    );

    unlistenFns.push(
        await listen<LocalMetrics>("desktop-widget:local-metrics", (event) => {
            localMetrics.value = event.payload;
            pushSeries(cpuSeries.value, event.payload.cpu_percent);
            pushSeries(memSeries.value, event.payload.memory_used_percent);
            pushSeries(netUpSeries.value, event.payload.network_up_bps);
            pushSeries(netDownSeries.value, event.payload.network_down_bps);
        }),
    );

    unlistenFns.push(
        await listen<YunyiUsageListView>(
            "desktop-widget:yunyi-usage-list",
            (event) => {
                yunyiList.value = event.payload;
                if (yunyiActiveIndex.value >= yunyiItems.value.length) {
                    yunyiActiveIndex.value = 0;
                }
                startYunyiCarousel();
            },
        ),
    );

    startYunyiCarousel();
});

onUnmounted(() => {
    unlistenFns.splice(0).forEach((fn) => fn());
    clearYunyiCarousel();
});
</script>
