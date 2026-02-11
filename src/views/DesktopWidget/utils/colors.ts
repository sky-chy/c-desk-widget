function clamp(value: number, min: number, max: number) {
    if (!Number.isFinite(value)) return min;
    return Math.min(max, Math.max(min, value));
}

function hexToRgb(hex: string) {
    const raw = `${hex}`.trim().replace(/^#/, "");
    if (raw.length === 3) {
        const r = parseInt(raw[0] + raw[0], 16);
        const g = parseInt(raw[1] + raw[1], 16);
        const b = parseInt(raw[2] + raw[2], 16);
        if ([r, g, b].some((v) => !Number.isFinite(v))) return null;
        return { r, g, b };
    }
    if (raw.length !== 6) return null;

    const r = parseInt(raw.slice(0, 2), 16);
    const g = parseInt(raw.slice(2, 4), 16);
    const b = parseInt(raw.slice(4, 6), 16);
    if ([r, g, b].some((v) => !Number.isFinite(v))) return null;
    return { r, g, b };
}

function rgbToHex(r: number, g: number, b: number) {
    const rr = clamp(Math.round(r), 0, 255).toString(16).padStart(2, "0");
    const gg = clamp(Math.round(g), 0, 255).toString(16).padStart(2, "0");
    const bb = clamp(Math.round(b), 0, 255).toString(16).padStart(2, "0");
    return `#${rr}${gg}${bb}`;
}

function lerp(a: number, b: number, t: number) {
    return a + (b - a) * t;
}

function lerpHexColor(fromHex: string, toHex: string, t: number) {
    const from = hexToRgb(fromHex);
    const to = hexToRgb(toHex);
    if (!from || !to) return toHex;

    const tt = clamp(t, 0, 1);
    return rgbToHex(
        lerp(from.r, to.r, tt),
        lerp(from.g, to.g, tt),
        lerp(from.b, to.b, tt),
    );
}

export function metricHeatColor(
    percent: number,
    baseColor = "#6366f1",
    start = 80,
    end = 100,
    hotColor = "#ef4444",
) {
    const p = clamp(percent, 0, 100);
    if (p <= start) return baseColor;
    if (p >= end) return hotColor;
    const t = (p - start) / Math.max(1e-6, end - start);
    return lerpHexColor(baseColor, hotColor, t);
}

