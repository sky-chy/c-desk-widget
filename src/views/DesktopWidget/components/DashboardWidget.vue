<template>
    <div class="h-full w-full grid grid-cols-2 gap-3">
        <div
            class="rounded-2xl border border-slate-200/70 bg-white/55 px-3 py-2 flex flex-col justify-between box-border"
        >
            <div class="flex items-center justify-between">
                <div class="min-w-0">
                    <div class="text-[12px] font-700 text-slate-700">
                        云驿今日
                    </div>
                    <div
                        v-if="yunyiKeyLabel"
                        class="mt-0.5 text-[10px] font-600 text-slate-500 truncate"
                    >
                        {{ yunyiKeyLabel }}
                    </div>
                </div>
                <div
                    v-if="statusText"
                    class="text-[11px] font-700"
                    :class="statusOk ? 'text-emerald-600' : 'text-amber-600'"
                >
                    {{ statusText }}
                </div>
            </div>

            <div class="mt-2 flex items-center gap-3">
                <ProgressRing
                    :value="usedPercent"
                    :size="88"
                    :stroke-width="10"
                    :text="usedText"
                />
                <div class="min-w-0 flex-1">
                    <div class="text-[11px] font-600 text-slate-500">剩余</div>
                    <div class="text-[20px] font-900 text-slate-900 truncate">
                        {{ remainingText }}
                    </div>
                    <div
                        v-if="yunyiError"
                        class="mt-1 text-[11px] font-600 text-amber-700 truncate"
                    >
                        {{ yunyiError.message }}
                    </div>
                    <template v-else>
                        <div class="mt-1 text-[11px] font-600 text-slate-500">
                            今日额度
                            <span class="text-slate-700 font-800">{{
                                quotaText
                            }}</span>
                        </div>
                        <div class="mt-0.5 text-[11px] font-600 text-slate-500">
                            已用
                            <span class="text-slate-700 font-800">{{
                                spentText
                            }}</span>
                        </div>
                    </template>
                </div>
            </div>

            <div
                class="mt-2 h-2.5 w-full rounded-full bg-slate-200/80 overflow-hidden"
            >
                <div
                    class="h-full rounded-full bg-gradient-to-r from-indigo-500 to-indigo-600 transition-[width] duration-300 ease-out"
                    :style="{
                        width: `${Math.max(0, Math.min(100, 100 - usedPercent))}%`,
                    }"
                ></div>
            </div>
        </div>

        <div
            class="rounded-2xl border border-slate-200/70 bg-white/55 p-3 box-border"
        >
            <div class="flex items-center justify-between">
                <div class="text-[12px] font-700 text-slate-700">本地指标</div>
                <div class="text-[10px] font-600 text-slate-500">
                    {{ updatedAtText }}
                </div>
            </div>

            <div class="mt-2 grid grid-cols-2 gap-2">
                <div
                    v-if="settings.metrics.cpu"
                    class="rounded-xl border border-slate-200/70 bg-white/55 px-2 py-2 box-border"
                >
                    <div class="flex items-center justify-between">
                        <div class="text-[10px] font-700 text-slate-500">
                            CPU
                        </div>
                        <div class="text-[12px] font-900 text-slate-800">
                            {{ cpuText }}
                        </div>
                    </div>
	                    <div class="mt-1 flex items-center gap-2">
	                        <ProgressRing
	                            :value="localMetrics?.cpu_percent ?? 0"
	                            :size="46"
	                            :stroke-width="7"
	                            :color="cpuRingColor"
	                            :show-text="false"
	                        />
	                        <div class="flex-1 min-w-0 h-[26px]">
	                            <MiniSparkline
	                                :values="cpuSeries"
	                                :height="26"
	                                :stroke="cpuRingColor"
	                                responsive
	                            />
	                        </div>
	                    </div>
	                </div>

                <div
                    v-if="settings.metrics.memory"
                    class="rounded-xl border border-slate-200/70 bg-white/55 px-2 py-2 box-border"
                >
                    <div class="flex items-center justify-between">
                        <div class="text-[10px] font-700 text-slate-500">
                            内存
                        </div>
                        <div class="text-[12px] font-900 text-slate-800">
                            {{ memText }}
                        </div>
                    </div>
	                    <div class="mt-1 flex items-center gap-2">
	                        <ProgressRing
	                            :value="localMetrics?.memory_used_percent ?? 0"
	                            :size="46"
	                            :stroke-width="7"
	                            :color="memRingColor"
	                            :show-text="false"
	                        />
	                        <div class="flex-1 min-w-0 h-[26px]">
	                            <MiniSparkline
	                                :values="memSeries"
	                                :height="26"
	                                :stroke="memRingColor"
	                                responsive
	                            />
	                        </div>
	                    </div>
	                </div>
            </div>

            <div
                v-if="settings.metrics.network"
                class="mt-2 rounded-xl border border-slate-200/70 bg-white/55 px-2 py-2 box-border"
            >
                <div class="flex items-center justify-between gap-2">
                    <div class="text-[10px] font-700 text-slate-500 truncate">
                        {{ adapterText }}
                    </div>
                    <div
                        class="text-[10px] font-600 text-slate-500 whitespace-nowrap"
                    >
                        ↑ {{ upText }} · ↓ {{ downText }}
                    </div>
                </div>
                <div class="mt-1 grid grid-cols-2 gap-2">
                    <div class="h-[28px]">
                        <MiniSparkline
                            :values="netUpSeries"
                            :height="28"
                            stroke="#10b981"
                            responsive
                        />
                    </div>
                    <div class="h-[28px]">
                        <MiniSparkline
                            :values="netDownSeries"
                            :height="28"
                            stroke="#6366f1"
                            responsive
                        />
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
    cpuSeries: number[];
    memSeries: number[];
    netUpSeries: number[];
    netDownSeries: number[];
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
    return formatDollars(props.yunyiUsage.daily_quota_dollars, 2);
});
const spentText = computed(() => {
    if (!props.yunyiUsage) return "--";
    return formatDollars(props.yunyiUsage.daily_spent_dollars, 2);
});

const statusOk = computed(() => !!props.yunyiUsage && !props.yunyiError);
const statusText = computed(() => {
    if (!props.settings.metrics.yunyi) return "";
    if (props.yunyiError) return yunyiNotConfigured.value ? "未配置" : "离线";
    if (props.yunyiUsage) return "在线";
    return "";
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
    return "网络趋势";
});

const updatedAtText = computed(() => {
    const ms = props.localMetrics?.updated_at_ms ?? 0;
    if (!ms) return "";
    const d = new Date(ms);
    return `更新 ${d.toLocaleTimeString()}`;
});
</script>
