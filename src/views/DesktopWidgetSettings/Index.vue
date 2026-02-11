<template>
    <div class="max-w-5xl mx-auto w-full px-6 py-6 box-border">
        <div class="flex items-start justify-between gap-4 mb-6">
            <div>
                <div class="text-2xl font-900 text-slate-900">桌面小组件</div>
                <div class="mt-1 text-slate-500 text-sm">
                    置顶常驻 · 默认穿透 · 悬停按住 Ctrl/Alt 解锁交互 ·
                    支持托盘与开机自启
                </div>
            </div>
            <div class="flex items-center gap-2">
                <el-button
                    type="primary"
                    :loading="saving"
                    @click="saveSettings"
                >
                    保存设置
                </el-button>
            </div>
        </div>

        <div class="grid grid-cols-1 lg:grid-cols-2 gap-5">
            <el-card
                class="rounded-2xl border border-slate-200/70"
                shadow="never"
            >
                <template #header>
                    <div class="flex items-center justify-between">
                        <div class="font-800 text-slate-800">开关与显示</div>
                        <div class="text-xs text-slate-500">
                            当前：{{ form.visible ? "显示" : "隐藏" }}
                        </div>
                    </div>
                </template>

                <el-form label-width="140px" :model="form">
                    <el-form-item label="启用小组件">
                        <el-switch v-model="form.enabled" />
                        <span class="ml-3 text-xs text-slate-500">
                            关闭后将不再创建/显示小组件窗口
                        </span>
                    </el-form-item>

                    <el-form-item label="显示小组件">
                        <el-switch
                            v-model="form.visible"
                            :disabled="!form.enabled"
                            @change="toggleVisible"
                        />
                        <span class="ml-3 text-xs text-slate-500">
                            立即生效（无需保存）
                        </span>
                    </el-form-item>

                    <el-form-item label="风格">
                        <el-segmented
                            v-model="form.style"
                            :options="styleOptions"
                            :disabled="!form.enabled"
                            class="w-full"
                        />
                    </el-form-item>

                    <el-form-item label="展示内容">
                        <el-checkbox
                            v-model="form.metrics.yunyi"
                            :disabled="!form.enabled"
                        >
                            云驿剩余用量
                        </el-checkbox>
                        <el-checkbox
                            v-model="form.metrics.cpu"
                            :disabled="!form.enabled"
                        >
                            CPU
                        </el-checkbox>
                        <el-checkbox
                            v-model="form.metrics.memory"
                            :disabled="!form.enabled"
                        >
                            内存
                        </el-checkbox>
                        <el-checkbox
                            v-model="form.metrics.network"
                            :disabled="!form.enabled"
                        >
                            网络
                        </el-checkbox>
                    </el-form-item>
                </el-form>
            </el-card>

            <el-card
                class="rounded-2xl border border-slate-200/70"
                shadow="never"
            >
                <template #header>
                    <div class="flex items-center justify-between">
                        <div class="font-800 text-slate-800">交互与刷新</div>
                        <div class="text-xs text-slate-500">
                            {{ modifierLabel }}
                        </div>
                    </div>
                </template>

                <el-form label-width="140px" :model="form">
                    <el-form-item label="解锁按键">
                        <el-radio-group v-model="form.unlock_modifier">
                            <el-radio label="any">Ctrl/Alt 任意</el-radio>
                            <el-radio label="ctrl">Ctrl</el-radio>
                            <el-radio label="alt">Alt</el-radio>
                        </el-radio-group>
                    </el-form-item>

                    <el-form-item label="本地刷新频率">
                        <div class="flex items-center gap-3">
                            <el-input-number
                                v-model="form.refresh_interval_ms"
                                :min="200"
                                :max="5000"
                                :step="100"
                                :disabled="!form.enabled"
                            />
                            <span class="text-xs text-slate-500">ms</span>
                        </div>
                    </el-form-item>

                    <el-form-item label="随系统启动">
                        <el-switch
                            v-model="form.auto_start_enabled"
                            :disabled="!form.enabled"
                        />
                        <span class="ml-3 text-xs text-slate-500">
                            仅对当前用户生效
                        </span>
                    </el-form-item>

                    <el-form-item label="启动后自动显示小组件">
                        <el-switch
                            v-model="form.auto_show_widget_on_launch"
                            :disabled="!form.enabled"
                        />
                        <span class="ml-3 text-xs text-slate-500">
                            开启后下次启动将自动隐藏主窗口
                        </span>
                    </el-form-item>
                </el-form>
            </el-card>

            <el-card
                class="rounded-2xl border border-slate-200/70"
                shadow="never"
            >
                <template #header>
                    <div class="flex items-center justify-between">
                        <div class="font-800 text-slate-800">网络网卡</div>
                        <el-button
                            link
                            type="primary"
                            @click="refreshAdapters"
                            :loading="adaptersLoading"
                        >
                            刷新列表
                        </el-button>
                    </div>
                </template>

                <el-form label-width="140px" :model="form">
                    <el-form-item label="选择策略">
                        <el-radio-group v-model="form.network_adapter_mode">
                            <el-radio label="auto">自动优先</el-radio>
                            <el-radio label="manual">手动指定</el-radio>
                        </el-radio-group>
                    </el-form-item>

                    <el-form-item
                        v-if="form.network_adapter_mode === 'manual'"
                        label="指定网卡"
                    >
                        <el-select
                            v-model="form.network_adapter_id"
                            placeholder="请选择网卡"
                            filterable
                            class="w-full"
                        >
                            <el-option
                                v-for="item in adapters"
                                :key="item.id"
                                :label="item.name"
                                :value="item.id"
                            />
                        </el-select>
                    </el-form-item>

                    <el-form-item label="当前网卡">
                        <div class="text-sm text-slate-700">
                            {{ localAdapterText }}
                        </div>
                    </el-form-item>
                </el-form>
            </el-card>

            <el-card
                class="rounded-2xl border border-slate-200/70"
                shadow="never"
            >
                <template #header>
                    <div class="flex items-center justify-between">
                        <div class="font-800 text-slate-800">云驿用量</div>
                        <div class="flex items-center gap-2">
                            <el-button
                                type="primary"
                                plain
                                size="small"
                                :disabled="
                                    !form.enabled ||
                                    !form.metrics.yunyi ||
                                    !yunyiHasAnyKey
                                "
                                :loading="testingYunyi"
                                @click="testYunyi"
                            >
                                测试/立即刷新
                            </el-button>
                        </div>
                    </div>
                </template>

                <el-form label-width="140px" :model="form">
                    <el-form-item label="Key 配置">
                        <div class="w-full">
                            <div
                                class="text-xs text-slate-500 leading-relaxed break-words"
                            >
                                云驿 Key 将仅保存在本机配置文件中，支持多个 Key
                                轮播展示。
                            </div>

                            <div class="mt-2 flex items-center gap-2 flex-wrap">
                                <span class="text-xs text-slate-600">
                                    已配置：{{ yunyiKeyCount }} 个
                                </span>
                                <template v-if="yunyiKeyPreviews.length">
                                    <span class="text-xs text-slate-400"
                                        >·</span
                                    >
                                    <span class="text-xs text-slate-500">
                                        示例：
                                    </span>
                                    <el-tag
                                        v-for="(
                                            preview, idx
                                        ) in yunyiKeyPreviews.slice(0, 3)"
                                        :key="idx"
                                        size="small"
                                        type="info"
                                    >
                                        {{ preview }}
                                    </el-tag>
                                    <span
                                        v-if="yunyiKeyPreviews.length > 3"
                                        class="text-xs text-slate-400"
                                    >
                                        等
                                    </span>
                                </template>
                                <span
                                    v-else
                                    class="text-xs text-amber-700 bg-amber-50 border border-amber-200 rounded px-2 py-1"
                                >
                                    未配置 Key
                                </span>
                            </div>

                            <div class="mt-3">
                                <el-input
                                    v-model="yunyiKeysDraft"
                                    type="textarea"
                                    :rows="4"
                                    :disabled="!form.enabled"
                                    placeholder="每行一个 Key，可直接粘贴多行"
                                />
                                <div class="mt-2 flex items-center gap-2 flex-wrap">
                                    <el-button
                                        type="primary"
                                        :loading="savingYunyiKeys"
                                        :disabled="!form.enabled"
                                        @click="saveYunyiKeys"
                                    >
                                        保存 Key
                                    </el-button>
                                    <el-button
                                        type="danger"
                                        plain
                                        :loading="savingYunyiKeys"
                                        :disabled="
                                            !form.enabled || !yunyiHasAnyKey
                                        "
                                        @click="clearYunyiKeys"
                                    >
                                        清空 Key
                                    </el-button>
                                    <div class="text-xs text-slate-500">
                                        保存后不会在页面回显明文 Key
                                    </div>
                                </div>
                            </div>
                        </div>
                    </el-form-item>

                    <el-form-item label="刷新频率">
                        <div class="flex items-center gap-3 flex-wrap">
                            <el-input-number
                                v-model="yunyiRefreshIntervalSec"
                                :min="MIN_YUNYI_REFRESH_SEC"
                                :max="MAX_YUNYI_REFRESH_SEC"
                                :step="5"
                                controls-position="right"
                                :disabled="!form.enabled || !form.metrics.yunyi"
                                class="w-32"
                            />
                            <span class="text-xs text-slate-500">秒</span>
                        </div>
                        <div class="mt-1 text-xs text-slate-500">
                            严禁设置过短刷新频率，建议 ≥ 60 秒（应用强制最小 30 秒）
                        </div>
                    </el-form-item>

                    <el-form-item label="轮播间隔">
                        <div class="flex items-center gap-3 flex-wrap">
                            <el-input-number
                                v-model="yunyiCarouselIntervalSec"
                                :min="3"
                                :max="3600"
                                :step="1"
                                controls-position="right"
                                :disabled="
                                    !form.enabled ||
                                    !form.metrics.yunyi ||
                                    !yunyiHasMultipleKeys
                                "
                                class="w-32"
                            />
                            <span class="text-xs text-slate-500">秒</span>
                        </div>
                        <div class="mt-1 text-xs text-slate-500">
                            仅在配置多个密钥时生效
                        </div>
                    </el-form-item>

                    <el-form-item label="状态">
                        <div class="flex items-center gap-3">
                            <div
                                class="px-2 py-1 rounded-full text-xs font-700"
                                :class="yunyiStatusClass"
                            >
                                {{ yunyiStatusText }}
                            </div>
                            <div class="text-xs text-slate-500 truncate">
                                {{ yunyiFirstErrorText }}
                            </div>
                        </div>
                    </el-form-item>

                    <el-form-item label="今日剩余">
                        <div class="flex items-center gap-4">
                            <ProgressRing
                                :value="usedPercent"
                                :size="64"
                                :stroke-width="8"
                                :text="`${usedPercent.toFixed(0)}%`"
                            />
                            <div class="min-w-0">
                                <div class="text-lg font-900 text-slate-900">
                                    {{ remainingText }}
                                </div>
                                <div class="text-xs text-slate-500 mt-0.5">
                                    今日额度 {{ quotaText }} · 已用
                                    {{ spentText }}
                                </div>
                                <div class="text-xs text-slate-500 mt-0.5">
                                    下次重置
                                    {{ nextResetAtText }}
                                </div>
                            </div>
                        </div>
                    </el-form-item>
                </el-form>
            </el-card>
        </div>
    </div>
</template>

<script setup lang="ts">
import { invoke, isTauri } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { ElMessage } from "element-plus";
import { computed, onMounted, onUnmounted, reactive, ref } from "vue";
import ProgressRing from "../DesktopWidget/components/ProgressRing.vue";
import type {
    DesktopWidgetSettings,
    DesktopWidgetSettingsView,
    LocalMetrics,
    NetworkAdapterInfo,
    YunyiUsageListView,
} from "../DesktopWidget/types";
import { formatDollars } from "../DesktopWidget/utils/formatters";

const MIN_YUNYI_REFRESH_SEC = 30;
const MAX_YUNYI_REFRESH_SEC = 3600;

const saving = ref(false);
const adaptersLoading = ref(false);
const testingYunyi = ref(false);
const savingYunyiKeys = ref(false);

const adapters = ref<NetworkAdapterInfo[]>([]);
const localMetrics = ref<LocalMetrics | null>(null);
const yunyiList = ref<YunyiUsageListView | null>(null);

const yunyiKeyPreviews = ref<string[]>([]);
const yunyiKeysDraft = ref("");

const form = reactive<DesktopWidgetSettings>({
    enabled: true,
    visible: false,
    style: "bar",
    metrics: { cpu: true, memory: true, network: true, yunyi: true },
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

const styleOptions = [
    { label: "横条", value: "bar" },
    { label: "仪表板", value: "dashboard" },
    { label: "卡片", value: "card" },
];

const modifierLabel = computed(() => {
    if (form.unlock_modifier === "ctrl") return "Ctrl 解锁";
    if (form.unlock_modifier === "alt") return "Alt 解锁";
    return "Ctrl/Alt 解锁";
});

const localAdapterText = computed(() => {
    const name = localMetrics.value?.network_adapter_name;
    return name && name.trim() ? name : "自动选择/暂无数据";
});

const usedPercent = computed(() => {
    const used = yunyiList.value?.items?.[0]?.usage?.daily_used_percent ?? 0;
    if (!Number.isFinite(used)) return 0;
    return Math.max(0, Math.min(100, used));
});

const remainingText = computed(() => {
    const usage = yunyiList.value?.items?.[0]?.usage;
    if (!usage) return "--";
    return formatDollars(usage.remaining_dollars, 2);
});
const quotaText = computed(() => {
    const usage = yunyiList.value?.items?.[0]?.usage;
    if (!usage) return "--";
    return formatDollars(usage.daily_quota_dollars, 2);
});
const spentText = computed(() => {
    const usage = yunyiList.value?.items?.[0]?.usage;
    if (!usage) return "--";
    return formatDollars(usage.daily_spent_dollars, 2);
});

const nextResetAtText = computed(
    () => yunyiList.value?.items?.[0]?.usage?.next_reset_at || "--",
);

const yunyiKeyCount = computed(() => yunyiKeyPreviews.value.length);
const yunyiHasMultipleKeys = computed(() => yunyiKeyCount.value >= 2);
const yunyiHasAnyKey = computed(() => yunyiKeyCount.value >= 1);

const yunyiRefreshIntervalSec = computed<number>({
    get() {
        const ms = Number(form.yunyi_refresh_interval_ms);
        if (!Number.isFinite(ms) || ms <= 0) return MIN_YUNYI_REFRESH_SEC;
        const sec = Math.round(ms / 1000);
        return Math.min(
            MAX_YUNYI_REFRESH_SEC,
            Math.max(MIN_YUNYI_REFRESH_SEC, sec),
        );
    },
    set(value) {
        const sec = Number(value);
        const normalized = Number.isFinite(sec)
            ? Math.min(
                  MAX_YUNYI_REFRESH_SEC,
                  Math.max(MIN_YUNYI_REFRESH_SEC, Math.round(sec)),
              )
            : MIN_YUNYI_REFRESH_SEC;
        form.yunyi_refresh_interval_ms = normalized * 1000;
    },
});

const yunyiCarouselIntervalSec = computed<number>({
    get() {
        const ms = Number(form.yunyi_carousel_interval_ms);
        if (!Number.isFinite(ms) || ms <= 0) return 10;
        return Math.max(1, Math.round(ms / 1000));
    },
    set(value) {
        const sec = Number(value);
        const normalized = Number.isFinite(sec)
            ? Math.max(1, Math.round(sec))
            : 10;
        form.yunyi_carousel_interval_ms = normalized * 1000;
    },
});

const yunyiStatusText = computed(() => {
    if (!form.enabled || !form.metrics.yunyi) return "未启用";
    if (!yunyiHasAnyKey.value) return "未配置 Key";
    const items = yunyiList.value?.items ?? [];
    if (!items.length) return "等待数据";
    const total = Math.max(1, yunyiKeyCount.value);
    const online = items.filter((x) => !!x.usage).length;
    return `在线 ${online}/${total}`;
});

const yunyiFirstErrorText = computed(() => {
    const items = yunyiList.value?.items ?? [];
    const first = items.find((x) => x.error)?.error;
    if (!first) return "";
    return first.message || "";
});

const yunyiStatusClass = computed(() => {
    if (!form.enabled || !form.metrics.yunyi) {
        return "bg-slate-50 text-slate-600 border border-slate-200";
    }
    if (!yunyiHasAnyKey.value) {
        return "bg-amber-50 text-amber-700 border border-amber-200";
    }
    const items = yunyiList.value?.items ?? [];
    if (!items.length)
        return "bg-slate-50 text-slate-600 border border-slate-200";
    const total = Math.max(1, yunyiKeyCount.value);
    const online = items.filter((x) => !!x.usage).length;
    if (online >= total)
        return "bg-emerald-50 text-emerald-700 border border-emerald-200";
    if (online === 0)
        return "bg-amber-50 text-amber-700 border border-amber-200";
    return "bg-indigo-50 text-indigo-700 border border-indigo-200";
});

const withTimeout = async <T>(
    promise: Promise<T>,
    timeoutMs: number,
    timeoutMessage: string,
): Promise<T> => {
    return await Promise.race([
        promise,
        new Promise<T>((_, reject) => {
            window.setTimeout(() => {
                reject(new Error(timeoutMessage));
            }, timeoutMs);
        }),
    ]);
};

async function loadSettings() {
    const view = await invoke<DesktopWidgetSettingsView>(
        "desktop_widget_load_settings",
    );
    Object.assign(form, view.settings);
    yunyiKeyPreviews.value = Array.isArray(view.yunyi_key_previews)
        ? [...view.yunyi_key_previews]
        : [];
}

async function saveSettings() {
    if (!isTauri()) {
        ElMessage.warning("当前为浏览器环境，无法保存桌面端设置");
        return;
    }

    saving.value = true;
    try {
        const view = await withTimeout(
            invoke<DesktopWidgetSettingsView>("desktop_widget_save_settings", {
                settings: { ...form, metrics: { ...form.metrics } },
            }),
            12_000,
            "保存超时：请稍后重试（如仍频繁出现，请重启应用）。",
        );
        Object.assign(form, view.settings);
        yunyiKeyPreviews.value = Array.isArray(view.yunyi_key_previews)
            ? [...view.yunyi_key_previews]
            : [];
        ElMessage.success("已保存，正在应用");
    } catch (error) {
        ElMessage.error(`保存失败：${String(error)}`);
    } finally {
        saving.value = false;
    }
}

function parseYunyiKeys(text: string) {
    return `${text}`
        .split(/\r?\n/)
        .map((x) => x.trim())
        .filter((x) => !!x);
}

async function saveYunyiKeys() {
    if (!isTauri()) {
        ElMessage.warning("当前为浏览器环境，无法保存云驿 Key");
        return;
    }

    const keys = parseYunyiKeys(yunyiKeysDraft.value);
    if (!keys.length) {
        ElMessage.warning("请输入至少 1 个云驿 Key（每行一个）");
        return;
    }

    savingYunyiKeys.value = true;
    try {
        const previews = await invoke<string[]>(
            "desktop_widget_save_yunyi_keys",
            { keys },
        );
        yunyiKeyPreviews.value = Array.isArray(previews) ? [...previews] : [];
        yunyiKeysDraft.value = "";
        ElMessage.success("云驿 Key 已保存");
    } catch (error) {
        ElMessage.error(`保存云驿 Key 失败：${String(error)}`);
    } finally {
        savingYunyiKeys.value = false;
    }
}

async function clearYunyiKeys() {
    if (!isTauri()) {
        ElMessage.warning("当前为浏览器环境，无法清空云驿 Key");
        return;
    }

    savingYunyiKeys.value = true;
    try {
        const previews = await invoke<string[]>(
            "desktop_widget_save_yunyi_keys",
            { keys: [] },
        );
        yunyiKeyPreviews.value = Array.isArray(previews) ? [...previews] : [];
        yunyiKeysDraft.value = "";
        yunyiList.value = null;
        ElMessage.success("已清空云驿 Key");
    } catch (error) {
        ElMessage.error(`清空云驿 Key 失败：${String(error)}`);
    } finally {
        savingYunyiKeys.value = false;
    }
}

async function toggleVisible(value: boolean) {
    try {
        await invoke(value ? "desktop_widget_show" : "desktop_widget_hide");
    } catch (error) {
        ElMessage.error(`操作失败：${String(error)}`);
        form.visible = !value;
    }
}

async function refreshAdapters() {
    adaptersLoading.value = true;
    try {
        adapters.value = await invoke<NetworkAdapterInfo[]>(
            "desktop_widget_list_network_adapters",
        );
    } catch (error) {
        ElMessage.error(`获取网卡列表失败：${String(error)}`);
    } finally {
        adaptersLoading.value = false;
    }
}

async function testYunyi() {
    if (!yunyiHasAnyKey.value) {
        ElMessage.warning("请先配置至少 1 个云驿 Key");
        return;
    }
    testingYunyi.value = true;
    try {
        yunyiList.value = await invoke<YunyiUsageListView>(
            "desktop_widget_fetch_yunyi_usage_list",
        );
        ElMessage.success("获取云驿用量成功");
    } catch (error) {
        const message = `获取云驿用量失败：${String(error)}`;
        ElMessage.error(message);
    } finally {
        testingYunyi.value = false;
    }
}

const unlistenFns: UnlistenFn[] = [];

onMounted(async () => {
    if (!isTauri()) return;
    try {
        await loadSettings();
    } catch (error) {
        ElMessage.error(`加载设置失败：${String(error)}`);
    }
    await refreshAdapters();

    // 订阅后台推送，用于预览与状态显示
    unlistenFns.push(
        await listen<LocalMetrics>("desktop-widget:local-metrics", (event) => {
            localMetrics.value = event.payload;
        }),
    );
    unlistenFns.push(
        await listen<YunyiUsageListView>(
            "desktop-widget:yunyi-usage-list",
            (event) => {
                yunyiList.value = event.payload;
            },
        ),
    );
});

onUnmounted(() => {
    unlistenFns.splice(0).forEach((fn) => fn());
});
</script>

<style scoped>
:deep(.el-card__header) {
    border-bottom: 1px solid rgba(226, 232, 240, 0.8);
}
</style>
