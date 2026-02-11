<template>
    <div class="h-full w-full flex flex-col gap-2">
        <div class="min-w-0 px-2 box-border">
            <div class="flex items-baseline gap-2 min-w-0">
                <div class="text-[11px] font-600 text-slate-600 shrink-0">
                    云驿剩余
                </div>
                <div
                    v-if="yunyiMetaText"
                    class="min-w-0 flex-1 flex items-baseline justify-end gap-1 text-[11px] font-600 text-slate-500"
                >
                    <span class="min-w-0 truncate">{{ yunyiMetaText }}</span>
                    <span
                        v-if="yunyiWarnText"
                        class="shrink-0"
                        :class="yunyiWarnClass"
                    >
                        · {{ yunyiWarnText }}
                    </span>
                </div>
                <div
                    v-if="yunyiStatusText"
                    class="text-[11px] font-600 whitespace-nowrap shrink-0"
                    :class="
                        yunyiStatusOk ? 'text-emerald-600' : 'text-amber-600'
                    "
                >
                    {{ yunyiStatusText }}
                </div>
            </div>

            <div
                v-if="compact"
                class="mt-1 flex items-center justify-between gap-3"
            >
                <div class="flex items-center gap-3 min-w-0 flex-1">
                    <ProgressRing
                        :value="remainingPercent"
                        :size="38"
                        :stroke-width="6"
                        :color="yunyiRingColor"
                        :text="yunyiRingText"
                    />
                    <div class="min-w-0">
                        <div
                            class="text-[18px] font-800 text-slate-900 truncate leading-tight"
                        >
                            {{ remainingText }}
                        </div>
                        <div
                            class="mt-0.5 text-[11px] font-600 text-slate-500 truncate"
                        >
                            {{ quotaText }}
                        </div>
                    </div>
                </div>
                <div
                    v-if="showYunyiSideInfo"
                    class="shrink-0 text-right leading-tight"
                >
                    <div class="text-[10px] font-600 text-slate-500">已用</div>
                    <div class="text-[12px] font-900 text-slate-800">
                        {{ spentText }}
                    </div>
                    <div
                        class="mt-0.5 text-[10px] font-600 text-slate-500 whitespace-nowrap"
                    >
                        请求 {{ dailyRequestText }} · Token {{ totalTokenText }}
                    </div>
                </div>
            </div>
            <template v-else>
                <div class="mt-0.5 flex items-center justify-between gap-3">
                    <div class="text-[18px] font-800 text-slate-900 truncate">
                        {{ remainingText }}
                    </div>
                    <div
                        class="text-[11px] font-600 text-slate-500 whitespace-nowrap"
                    >
                        {{ quotaText }}
                    </div>
                </div>

                <div
                    class="mt-1.5 h-2.5 w-full rounded-full bg-slate-200/80 overflow-hidden"
                >
                    <div
                        class="h-full rounded-full bg-gradient-to-r from-indigo-500 to-indigo-600 transition-[width] duration-300 ease-out"
                        :style="{
                            width: `${Math.max(0, Math.min(100, remainingPercent))}%`,
                        }"
                    ></div>
                </div>
            </template>
        </div>

        <div class="flex items-center gap-2 flex-wrap">
            <div
                v-if="settings.metrics.cpu"
                class="flex items-center gap-2 rounded-xl border border-slate-200/70 bg-white/55 px-2 py-1 box-border"
            >
                <ProgressRing
                    :value="localMetrics?.cpu_percent ?? 0"
                    :size="30"
                    :stroke-width="5"
                    :color="cpuRingColor"
                    :show-text="false"
                />
                <div class="leading-tight">
                    <div class="text-[10px] font-600 text-slate-500">CPU</div>
                    <div class="text-[12px] font-800 text-slate-800">
                        {{ cpuText }}
                    </div>
                </div>
            </div>

            <div
                v-if="settings.metrics.memory"
                class="flex items-center gap-2 rounded-xl border border-slate-200/70 bg-white/55 px-2 py-1 box-border"
            >
                <ProgressRing
                    :value="localMetrics?.memory_used_percent ?? 0"
                    :size="30"
                    :stroke-width="5"
                    :color="memRingColor"
                    :show-text="false"
                />
                <div class="leading-tight">
                    <div class="text-[10px] font-600 text-slate-500">内存</div>
                    <div class="text-[12px] font-800 text-slate-800">
                        {{ memText }}
                    </div>
                </div>
            </div>

            <div
                v-if="settings.metrics.network"
                class="flex items-center gap-2 rounded-xl border border-slate-200/70 bg-white/55 px-2 py-1 flex-1 box-border"
            >
                <div class="w-12 shrink-0">
                    <div class="h-[14px]">
                        <MiniSparkline
                            :values="netUpSeries ?? []"
                            :width="48"
                            :height="14"
                            stroke="#10b981"
                            :stroke-width="2"
                        />
                    </div>
                    <div class="mt-[2px] h-[14px]">
                        <MiniSparkline
                            :values="netDownSeries ?? []"
                            :width="48"
                            :height="14"
                            stroke="#6366f1"
                            :stroke-width="2"
                        />
                    </div>
                </div>

                <div class="min-w-0 flex-1">
                    <div class="text-[10px] font-600 text-slate-500 truncate">
                        {{ adapterText }}
                    </div>
                    <div class="mt-0.5 flex items-center justify-between gap-2">
                        <div
                            class="text-[11px] font-800 text-slate-800 min-w-0 truncate"
                        >
                            ↑ {{ upText }}
                        </div>
                        <div
                            class="text-[11px] font-800 text-slate-800 min-w-0 truncate"
                        >
                            ↓ {{ downText }}
                        </div>
                    </div>
                </div>
            </div>
        </div>
    </div>
</template>

<script setup lang="ts">
import { computed } from "vue";
import type {
    DesktopWidgetSettings,
    LocalMetrics,
    YunyiErrorPayload,
    YunyiUsageView,
} from "../types";
import ProgressRing from "./ProgressRing.vue";
import MiniSparkline from "./MiniSparkline.vue";
import { formatBps, formatDollars, formatPercent } from "../utils/formatters";
import { metricHeatColor } from "../utils/colors";

const props = defineProps<{
    settings: DesktopWidgetSettings;
    localMetrics: LocalMetrics | null;
    yunyiUsage: YunyiUsageView | null;
    yunyiError: YunyiErrorPayload | null;
    yunyiKeyLabel?: string;
    netUpSeries?: number[];
    netDownSeries?: number[];
}>();

function pad2(value: number) {
    return `${value}`.padStart(2, "0");
}

function formatCountZh(value: number) {
    if (!Number.isFinite(value) || value < 0) return "--";
    const v = Math.floor(value);
    if (v < 10_000) return `${v}`;
    if (v < 100_000_000) {
        const wan = v / 10_000;
        const digits = wan < 10 ? 2 : wan < 100 ? 1 : 0;
        const text = wan.toFixed(digits).replace(/\.?0+$/, "");
        return `${text}万`;
    }
    const yi = v / 100_000_000;
    const digits = yi < 10 ? 2 : yi < 100 ? 1 : 0;
    const text = yi.toFixed(digits).replace(/\.?0+$/, "");
    return `${text}亿`;
}

function formatYmdHms(date: Date) {
    const year = date.getFullYear();
    const month = pad2(date.getMonth() + 1);
    const day = pad2(date.getDate());
    const hours = pad2(date.getHours());
    const minutes = pad2(date.getMinutes());
    const seconds = pad2(date.getSeconds());
    return `${year}-${month}-${day} ${hours}:${minutes}:${seconds}`;
}

const remainingText = computed(() => {
    if (!props.settings.metrics.yunyi) return "未启用";
    if (!props.yunyiUsage) {
        if (yunyiNotConfigured.value) return "未配置";
        return "--";
    }
    return formatDollars(props.yunyiUsage.remaining_dollars, 2);
});

const remainingPercent = computed(() => {
    if (!props.yunyiUsage) return 0;
    const used = Number(props.yunyiUsage.daily_used_percent);
    if (!Number.isFinite(used)) return 0;
    return 100 - Math.min(100, Math.max(0, used));
});

const showYunyiSideInfo = computed(
    () => props.settings.metrics.yunyi && !!props.yunyiUsage,
);

const compact = computed(
    () =>
        props.settings.metrics.cpu ||
        props.settings.metrics.memory ||
        props.settings.metrics.network,
);

const yunyiRingText = computed(() => {
    if (!props.settings.metrics.yunyi) return "--";
    if (!props.yunyiUsage) return "--";
    return `${Math.round(remainingPercent.value)}%`;
});

const yunyiNotConfigured = computed(() => {
    const msg = props.yunyiError?.message ?? "";
    return !!msg && msg.includes("未配置");
});

const yunyiRingColor = computed(() => {
    const p = remainingPercent.value;
    if (!props.settings.metrics.yunyi || !props.yunyiUsage) return "#94a3b8";
    if (p <= 15) return "#ef4444";
    if (p <= 35) return "#f59e0b";
    return "#6366f1";
});

const yunyiLastUsedDisplay = computed(() => {
    if (!props.settings.metrics.yunyi) return "";
    const s = props.yunyiUsage?.last_used_at;
    if (!s) return "";

    const d = new Date(s);
    const t = d.getTime();
    if (!Number.isFinite(t)) return "";

    const diffMs = Date.now() - t;
    if (!Number.isFinite(diffMs) || diffMs < 0 || diffMs > 60 * 60 * 1000) {
        return formatYmdHms(d);
    }

    const diffSec = Math.floor(diffMs / 1000);
    if (diffSec < 30) return "刚刚";
    if (diffSec < 60) return `${diffSec}秒前`;
    return `${Math.floor(diffSec / 60)}分钟前`;
});

const yunyiMetaText = computed(() => {
    if (!props.settings.metrics.yunyi) return "";

    const key = props.yunyiKeyLabel?.trim() || "";
    if (props.yunyiError) {
        const msg = props.yunyiError.message?.trim() || "";
        if (yunyiNotConfigured.value) {
            if (key) return `${key} · 未配置密钥`;
            return "未配置密钥";
        }
        if (key && msg) return `${key} · 离线：${msg}`;
        if (key) return `${key} · 离线`;
        if (msg) return `离线：${msg}`;
        return "离线";
    }

    const t = yunyiLastUsedDisplay.value;
    if (!t) return key;
    if (key) return `${key} · 最近使用：${t}`;
    return `最近使用：${t}`;
});

const yunyiWarnText = computed(() => {
    if (!props.settings.metrics.yunyi || !props.yunyiUsage) return "";
    const p = remainingPercent.value;
    if (p <= 15) return "告急";
    if (p <= 35) return "偏低";
    return "";
});

const yunyiWarnClass = computed(() => {
    const p = remainingPercent.value;
    if (p <= 15) return "text-red-600 font-700";
    if (p <= 35) return "text-amber-600 font-700";
    return "text-slate-500 font-600";
});

const quotaText = computed(() => {
    if (!props.yunyiUsage) return "--";
    return `今日额度 ${formatDollars(props.yunyiUsage.daily_quota_dollars, 2)}`;
});

const spentText = computed(() => {
    if (!props.yunyiUsage) return "--";
    return formatDollars(props.yunyiUsage.daily_spent_dollars, 2);
});

const dailyRequestText = computed(() => {
    if (!props.yunyiUsage) return "--";
    return formatCountZh(props.yunyiUsage.daily_request_count);
});

const totalTokenText = computed(() => {
    if (!props.yunyiUsage) return "--";
    return formatCountZh(props.yunyiUsage.total_tokens);
});

const cpuRingColor = computed(() =>
    metricHeatColor(props.localMetrics?.cpu_percent ?? 0, "#6366f1"),
);
const memRingColor = computed(() =>
    metricHeatColor(props.localMetrics?.memory_used_percent ?? 0, "#3b82f6"),
);

const cpuText = computed(() =>
    formatPercent(props.localMetrics?.cpu_percent ?? 0, 0),
);
const memText = computed(() =>
    formatPercent(props.localMetrics?.memory_used_percent ?? 0, 0),
);

const upText = computed(() =>
    formatBps(props.localMetrics?.network_up_bps ?? 0),
);
const downText = computed(() =>
    formatBps(props.localMetrics?.network_down_bps ?? 0),
);

const adapterText = computed(() => {
    const name = props.localMetrics?.network_adapter_name;
    if (name && name.trim()) return name;
    return "网络";
});

const yunyiStatusOk = computed(() => !!props.yunyiUsage && !props.yunyiError);
const yunyiStatusText = computed(() => {
    if (!props.settings.metrics.yunyi) return "";
    if (props.yunyiError) return yunyiNotConfigured.value ? "未配置" : "离线";
    if (props.yunyiUsage) return "在线";
    return "";
});
</script>
