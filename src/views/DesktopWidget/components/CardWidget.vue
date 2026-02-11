<template>
    <div class="h-full w-full flex flex-col gap-3">
        <div class="grid grid-cols-3 gap-2">
            <div
                class="rounded-2xl border border-slate-200/70 bg-white/55 px-2.5 py-2 box-border"
            >
                <div class="flex items-center justify-between gap-2 min-w-0">
                    <div class="text-[11px] font-700 text-slate-600 shrink-0">
                        今日额度
                    </div>
                    <div
                        v-if="yunyiKeyLabel"
                        class="text-[10px] font-600 text-slate-500 min-w-0 truncate text-right"
                    >
                        {{ yunyiKeyLabel }}
                    </div>
                </div>
                <div class="mt-1 flex items-center gap-2">
                    <ProgressRing
                        :value="usedPercent"
                        :size="58"
                        :stroke-width="8"
                        :text="usedText"
                    />
                    <div class="min-w-0">
                        <div class="text-[10px] font-600 text-slate-500">
                            剩余
                        </div>
                        <div
                            class="text-[13px] font-900 text-slate-900 truncate"
                        >
                            {{ remainingText }}
                        </div>
                        <div
                            v-if="yunyiError"
                            class="mt-0.5 text-[10px] font-600 text-amber-600 truncate"
                        >
                            {{ yunyiError.message }}
                        </div>
                        <div
                            v-else
                            class="mt-0.5 text-[10px] font-600 text-slate-500"
                        >
                            {{ quotaText }}
                        </div>
                    </div>
                </div>
            </div>

            <div
                class="rounded-2xl border border-slate-200/70 bg-white/55 px-2.5 py-2 box-border"
            >
                <div class="text-[11px] font-700 text-slate-600">请求次数</div>
                <div class="mt-1 flex items-center gap-2">
                    <ProgressRing
                        :value="requestPercent"
                        :size="58"
                        :stroke-width="8"
                        color="#10b981"
                        :text="requestText"
                    />
                    <div class="min-w-0">
                        <div class="text-[10px] font-600 text-slate-500">
                            今日
                        </div>
                        <div
                            class="text-[13px] font-900 text-slate-900 truncate"
                        >
                            {{ dailyRequestText }}
                        </div>
                        <div class="mt-0.5 text-[10px] font-600 text-slate-500">
                            总计 {{ totalRequestText }}
                        </div>
                    </div>
                </div>
            </div>

            <div
                class="rounded-2xl border border-slate-200/70 bg-white/55 px-2.5 py-2 box-border"
            >
                <div class="text-[11px] font-700 text-slate-600">Token</div>
                <div class="mt-1">
                    <div
                        class="flex items-center justify-between gap-2 text-[10px] font-600 text-slate-500 min-w-0"
                    >
                        <span class="shrink-0">输入</span>
                        <span
                            class="min-w-0 flex-1 text-right text-slate-700 font-800 truncate"
                        >
                            {{ inputTokenText }}
                        </span>
                    </div>
                    <div
                        class="mt-0.5 flex items-center justify-between gap-2 text-[10px] font-600 text-slate-500 min-w-0"
                    >
                        <span class="shrink-0">输出</span>
                        <span
                            class="min-w-0 flex-1 text-right text-slate-700 font-800 truncate"
                        >
                            {{ outputTokenText }}
                        </span>
                    </div>
                    <div
                        class="mt-1.5 h-2.5 w-full rounded-full bg-slate-200/80 overflow-hidden flex"
                    >
                        <div
                            class="h-full bg-emerald-500/90"
                            :style="{
                                width: `${Math.max(0, Math.min(100, inputTokenPercent))}%`,
                            }"
                        ></div>
                        <div
                            class="h-full bg-indigo-500/90"
                            :style="{
                                width: `${Math.max(0, Math.min(100, outputTokenPercent))}%`,
                            }"
                        ></div>
                    </div>
                    <div
                        class="mt-1 flex items-center justify-between gap-2 text-[10px] font-600 text-slate-500 min-w-0"
                    >
                        <span class="shrink-0">总计</span>
                        <span
                            class="min-w-0 flex-1 text-right text-slate-700 font-800 truncate"
                        >
                            {{ totalTokenText }}
                        </span>
                    </div>
                </div>
            </div>
        </div>

        <div
            v-if="showLocalPanel"
            class="flex-1 rounded-2xl border border-slate-200/70 bg-white/55 px-3 py-2 box-border"
        >
            <div class="flex items-center justify-between">
                <div class="text-[12px] font-700 text-slate-700">本地指标</div>
                <div class="text-[10px] font-600 text-slate-500 truncate">
                    {{ adapterText }}
                </div>
            </div>
            <div class="mt-2 flex items-center gap-2 flex-wrap">
                <div
                    v-if="settings.metrics.cpu"
                    class="flex items-center gap-2 rounded-xl border border-slate-200/70 bg-white/55 px-2 py-1 box-border"
                >
                    <ProgressRing
                        :value="localMetrics?.cpu_percent ?? 0"
                        :size="38"
                        :stroke-width="6"
                        :color="cpuRingColor"
                        :show-text="false"
                    />
                    <div>
                        <div class="text-[10px] font-600 text-slate-500">
                            CPU
                        </div>
                        <div class="text-[12px] font-900 text-slate-800">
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
                        :size="38"
                        :stroke-width="6"
                        :color="memRingColor"
                        :show-text="false"
                    />
                    <div>
                        <div class="text-[10px] font-600 text-slate-500">
                            内存
                        </div>
                        <div class="text-[12px] font-900 text-slate-800">
                            {{ memText }}
                        </div>
                    </div>
                </div>
                <div
                    v-if="settings.metrics.network"
                    class="flex items-center gap-2 rounded-xl border border-slate-200/70 bg-white/55 px-2 py-1 flex-1 min-w-[180px] min-h-[48px] box-border"
                >
                    <div class="text-[10px] font-700 text-slate-500 shrink-0">
                        网络
                    </div>

                    <div class="min-w-0 flex-1 grid grid-cols-2 gap-2">
                        <div class="min-w-0">
                            <div class="h-[14px] w-full">
                                <MiniSparkline
                                    :values="netUpSeries ?? []"
                                    :width="84"
                                    :height="14"
                                    stroke="#10b981"
                                    :stroke-width="2"
                                    responsive
                                />
                            </div>
                            <div
                                class="mt-[1px] text-[11px] font-900 text-slate-800 min-w-0 truncate"
                            >
                                ↑ {{ upText }}
                            </div>
                        </div>
                        <div class="min-w-0">
                            <div class="h-[14px] w-full">
                                <MiniSparkline
                                    :values="netDownSeries ?? []"
                                    :width="84"
                                    :height="14"
                                    stroke="#6366f1"
                                    :stroke-width="2"
                                    responsive
                                />
                            </div>
                            <div
                                class="mt-[1px] text-[11px] font-900 text-slate-800 min-w-0 truncate"
                            >
                                ↓ {{ downText }}
                            </div>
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

const usedPercent = computed(() => {
    if (!props.yunyiUsage) return 0;
    const used = Number(props.yunyiUsage.daily_used_percent);
    return Number.isFinite(used) ? Math.max(0, Math.min(100, used)) : 0;
});
const usedText = computed(() => {
    if (!props.yunyiUsage) return "--";
    return formatPercent(usedPercent.value, 0);
});

const yunyiNotConfigured = computed(() => {
    const msg = props.yunyiError?.message ?? "";
    return !!msg && msg.includes("未配置");
});

const remainingText = computed(() => {
    if (!props.settings.metrics.yunyi) return "未启用";
    if (!props.yunyiUsage) {
        if (yunyiNotConfigured.value) return "未配置";
        return "--";
    }
    return formatDollars(props.yunyiUsage.remaining_dollars, 2);
});
const quotaText = computed(() => {
    if (!props.yunyiUsage) return "--";
    return `额度 ${formatDollars(props.yunyiUsage.daily_quota_dollars, 2)}`;
});

const totalRequestCount = computed(() => props.yunyiUsage?.request_count ?? 0);
const dailyRequestCount = computed(
    () => props.yunyiUsage?.daily_request_count ?? 0,
);
const requestPercent = computed(() => {
    if (!props.yunyiUsage) return 0;
    const total = Number(totalRequestCount.value);
    const daily = Number(dailyRequestCount.value);
    if (!Number.isFinite(total) || total <= 0) return 0;
    if (!Number.isFinite(daily) || daily < 0) return 0;
    return Math.max(0, Math.min(100, (daily / total) * 100));
});
const requestText = computed(() => {
    if (!props.yunyiUsage) return "--";
    return formatPercent(requestPercent.value, 0);
});
const dailyRequestText = computed(() => {
    if (!props.yunyiUsage) return "--";
    return Number.isFinite(dailyRequestCount.value)
        ? `${dailyRequestCount.value}`
        : "--";
});
const totalRequestText = computed(() => {
    if (!props.yunyiUsage) return "--";
    return Number.isFinite(totalRequestCount.value)
        ? `${totalRequestCount.value}`
        : "--";
});

const inputTokens = computed(() => props.yunyiUsage?.input_tokens ?? 0);
const outputTokens = computed(() => props.yunyiUsage?.output_tokens ?? 0);
const totalTokens = computed(() => props.yunyiUsage?.total_tokens ?? 0);
const inputTokenPercent = computed(() => {
    const total = Number(totalTokens.value);
    if (!Number.isFinite(total) || total <= 0) return 0;
    return Math.max(
        0,
        Math.min(100, (Number(inputTokens.value) / total) * 100),
    );
});
const outputTokenPercent = computed(() => {
    const total = Number(totalTokens.value);
    if (!Number.isFinite(total) || total <= 0) return 0;
    return Math.max(
        0,
        Math.min(100, (Number(outputTokens.value) / total) * 100),
    );
});
const inputTokenText = computed(() =>
    props.yunyiUsage && Number.isFinite(inputTokens.value)
        ? `${inputTokens.value}`
        : "--",
);
const outputTokenText = computed(() =>
    props.yunyiUsage && Number.isFinite(outputTokens.value)
        ? `${outputTokens.value}`
        : "--",
);
const totalTokenText = computed(() =>
    props.yunyiUsage && Number.isFinite(totalTokens.value)
        ? `${totalTokens.value}`
        : "--",
);

const showLocalPanel = computed(() => {
    const m = props.settings.metrics;
    return !!(m.cpu || m.memory || m.network);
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
    return "自动网卡";
});
</script>
