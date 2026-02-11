<template>
    <svg
        :width="responsive ? '100%' : width"
        :height="responsive ? '100%' : height"
        :viewBox="`0 0 ${width} ${height}`"
        preserveAspectRatio="none"
        class="block"
    >
        <defs>
            <linearGradient :id="gradientId" x1="0" y1="0" x2="0" y2="1">
                <stop offset="0%" :stop-color="stroke" stop-opacity="0.28" />
                <stop offset="100%" :stop-color="stroke" stop-opacity="0" />
            </linearGradient>
        </defs>
        <path
            v-if="areaPath"
            :d="areaPath"
            :fill="`url(#${gradientId})`"
            stroke="none"
        />
        <polyline
            v-if="polylinePoints"
            :points="polylinePoints"
            fill="none"
            :stroke="stroke"
            :stroke-width="strokeWidth"
            stroke-linecap="round"
            stroke-linejoin="round"
        />
    </svg>
</template>

<script setup lang="ts">
import { computed } from "vue";

const props = withDefaults(
    defineProps<{
        values: number[];
        width?: number;
        height?: number;
        stroke?: string;
        strokeWidth?: number;
        responsive?: boolean;
    }>(),
    {
        width: 84,
        height: 24,
        stroke: "#6366f1",
        strokeWidth: 2,
        responsive: false,
    },
);

const gradientId = `spark-${Math.random().toString(36).slice(2)}`;

const normalized = computed(() => {
    const values = Array.isArray(props.values) ? props.values : [];
    if (values.length < 2) return [];
    return values.map((v) => (Number.isFinite(v) ? v : 0));
});

const polylinePoints = computed(() => {
    const values = normalized.value;
    if (values.length < 2) return "";

    const min = Math.min(...values);
    const max = Math.max(...values);
    const span = Math.max(1e-6, max - min);

    return values
        .map((v, idx) => {
            const x = (idx / (values.length - 1)) * props.width;
            const y = props.height - ((v - min) / span) * props.height;
            return `${x.toFixed(2)},${y.toFixed(2)}`;
        })
        .join(" ");
});

const areaPath = computed(() => {
    const points = polylinePoints.value;
    if (!points) return "";

    const first = points.split(" ")[0];
    const last = points.split(" ").slice(-1)[0];
    const [firstX] = first.split(",");
    const [lastX] = last.split(",");

    return `M ${first} L ${points
        .split(" ")
        .slice(1)
        .join(" L ")} L ${lastX},${props.height} L ${firstX},${props.height} Z`;
});
</script>
