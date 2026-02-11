<template>
    <div class="w-full h-full p-0 box-border select-none">
        <div
            class="relative h-full w-full bg-[rgba(255,255,255,0.86)] backdrop-blur-xl overflow-hidden"
        >
            <div
                class="h-8 flex items-center justify-between px-3 border-b border-slate-200/70 bg-[rgba(248,250,252,0.55)]"
            >
                <div class="flex items-center gap-2">
                    <div
                        class="h-2.5 w-2.5 rounded-full bg-gradient-to-br from-indigo-500 to-indigo-600 shadow-[0_0_0_3px_rgba(99,102,241,0.15)]"
                    ></div>
                    <div class="text-[12px] font-700 text-slate-800">
                        桌面小组件
                    </div>
                </div>

                <button
                    v-if="hoverMode === 'interactive'"
                    type="button"
                    class="h-6 px-2.5 rounded-full text-[11px] font-600 text-white bg-indigo-500 hover:bg-indigo-600 active:bg-indigo-700 shadow-[0_10px_22px_rgba(79,70,229,0.22)] transition-colors"
                    @mousedown.prevent="emit('drag')"
                >
                    拖拽
                </button>
                <div
                    v-else
                    class="h-6 px-2.5 rounded-full text-[11px] font-600 text-slate-500 bg-white/40 border border-slate-200/80"
                >
                    穿透
                </div>
            </div>

            <div class="h-[calc(100%-32px)] w-full px-3 py-2 box-border">
                <slot />
            </div>

            <transition name="fade">
                <div
                    v-if="hoverMode === 'hover_hint'"
                    class="absolute inset-x-0 bottom-2 flex items-center justify-center pointer-events-none"
                >
                    <div
                        class="px-3 py-1.5 rounded-full text-[12px] font-600 text-slate-700 bg-white/82 border border-slate-200/80 shadow-[0_10px_26px_rgba(15,23,42,0.12)] backdrop-blur-md"
                    >
                        按住
                        <span class="text-indigo-600">{{ modifierHint }}</span>
                        解锁交互
                    </div>
                </div>
            </transition>
        </div>
    </div>
</template>

<script setup lang="ts">
import { computed } from "vue";
import type { HoverMode, UnlockModifier } from "../types";

const props = defineProps<{
    hoverMode: HoverMode;
    unlockModifier: UnlockModifier;
}>();

const emit = defineEmits<{
    (e: "drag"): void;
}>();

const modifierHint = computed(() => {
    if (props.unlockModifier === "ctrl") return "Ctrl";
    if (props.unlockModifier === "alt") return "Alt";
    return "Ctrl/Alt";
});
</script>

<style scoped>
.fade-enter-active,
.fade-leave-active {
    transition: opacity 160ms ease;
}
.fade-enter-from,
.fade-leave-to {
    opacity: 0;
}
</style>
