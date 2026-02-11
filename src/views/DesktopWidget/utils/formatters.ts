export function formatPercent(value: number, digits = 0) {
    if (!Number.isFinite(value)) return "--%";
    return `${value.toFixed(digits)}%`;
}

export function formatDollars(value: number, digits = 2) {
    if (!Number.isFinite(value)) return "--";
    return `$${value.toFixed(digits)}`;
}

export function formatBytes(bytes: number) {
    if (!Number.isFinite(bytes) || bytes < 0) return "--";
    const units = ["B", "KB", "MB", "GB", "TB"];
    let v = bytes;
    let idx = 0;
    while (v >= 1024 && idx < units.length - 1) {
        v /= 1024;
        idx += 1;
    }
    const digits = idx === 0 ? 0 : idx === 1 ? 1 : 2;
    return `${v.toFixed(digits)} ${units[idx]}`;
}

export function formatBps(bps: number) {
    if (!Number.isFinite(bps) || bps < 0) return "--";
    const units = ["bps", "Kbps", "Mbps", "Gbps"];
    let v = bps;
    let idx = 0;
    while (v >= 1000 && idx < units.length - 1) {
        v /= 1000;
        idx += 1;
    }
    const digits = idx === 0 ? 0 : idx === 1 ? 1 : 2;
    return `${v.toFixed(digits)} ${units[idx]}`;
}
