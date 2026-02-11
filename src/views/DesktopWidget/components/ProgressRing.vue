<template>
    <div class="relative inline-flex items-center justify-center" :style="boxStyle">
        <svg
            :width="size"
            :height="size"
            :viewBox="`0 0 ${size} ${size}`"
            class="rotate-[-90deg]"
        >
            <circle
                :cx="center"
                :cy="center"
                :r="radius"
                :stroke="trackColor"
                :stroke-width="strokeWidth"
                fill="transparent"
                stroke-linecap="round"
            />
            <circle
                :cx="center"
                :cy="center"
                :r="radius"
                :stroke="color"
                :stroke-width="strokeWidth"
                fill="transparent"
                stroke-linecap="round"
                :stroke-dasharray="dashArray"
                :stroke-dashoffset="dashOffset"
                class="transition-[stroke-dashoffset] duration-300 ease-out"
            />
        </svg>
        <div
            v-if="showText"
            class="absolute inset-0 flex items-center justify-center text-[11px] font-600 text-slate-700"
        >
            {{ text }}
        </div>
    </div>
</template>

<script setup lang="ts">
import { computed } from "vue";

const props = withDefaults(
    defineProps<{
        value: number;
        size?: number;
        strokeWidth?: number;
        color?: string;
        trackColor?: string;
        text?: string;
        showText?: boolean;
    }>(),
    {
        size: 36,
        strokeWidth: 6,
        color: "#6366f1",
        trackColor: "rgba(226,232,240,0.85)",
        text: "",
        showText: true,
    },
);

const normalized = computed(() => {
    if (!Number.isFinite(props.value)) return 0;
    return Math.min(100, Math.max(0, props.value));
});

const center = computed(() => props.size / 2);
const radius = computed(() => (props.size - props.strokeWidth) / 2);
const circumference = computed(() => 2 * Math.PI * radius.value);
const dashArray = computed(() => `${circumference.value} ${circumference.value}`);
const dashOffset = computed(
    () => circumference.value * (1 - normalized.value / 100),
);
const boxStyle = computed(() => ({
    width: `${props.size}px`,
    height: `${props.size}px`,
}));
</script>
