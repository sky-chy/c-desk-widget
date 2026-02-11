export type DesktopWidgetStyle = "bar" | "dashboard" | "card";

export type UnlockModifier = "ctrl" | "alt" | "any";

export type NetworkAdapterMode = "auto" | "manual";

export interface DesktopWidgetMetricsEnabled {
    cpu: boolean;
    memory: boolean;
    network: boolean;
    yunyi: boolean;
}

export interface DesktopWidgetSettings {
    enabled: boolean;
    visible: boolean;
    style: DesktopWidgetStyle;
    metrics: DesktopWidgetMetricsEnabled;
    refresh_interval_ms: number;
    yunyi_refresh_interval_ms: number;
    yunyi_carousel_interval_ms: number;
    unlock_modifier: UnlockModifier;
    auto_start_enabled: boolean;
    auto_show_widget_on_launch: boolean;
    network_adapter_mode: NetworkAdapterMode;
    network_adapter_id?: number | null;
    position_x?: number | null;
    position_y?: number | null;
    width?: number | null;
    height?: number | null;
}

export interface DesktopWidgetSettingsView {
    settings: DesktopWidgetSettings;
    yunyi_key_previews: string[];
}

export interface NetworkAdapterInfo {
    id: number;
    name: string;
    description: string;
}

export interface LocalMetrics {
    cpu_percent: number;
    memory_used_percent: number;
    memory_used_bytes: number;
    memory_total_bytes: number;
    network_up_bps: number;
    network_down_bps: number;
    network_adapter_id?: number | null;
    network_adapter_name?: string | null;
    updated_at_ms: number;
}

export interface YunyiUsageView {
    key_preview: string;
    status: string;
    service_type: string;
    billing_type: string;
    daily_quota_dollars: number;
    daily_spent_dollars: number;
    daily_used_percent: number;
    remaining_dollars: number;
    next_reset_at: string;
    reset_timezone: string;
    total_spent_dollars: number;
    request_count: number;
    daily_request_count: number;
    input_tokens: number;
    output_tokens: number;
    total_tokens: number;
    activated_at: string;
    expires_at: string;
    last_used_at: string;
    fetched_at_ms: number;
}

export interface YunyiUsageItemView {
    key_preview: string;
    usage: YunyiUsageView | null;
    error: YunyiErrorPayload | null;
}

export interface YunyiUsageListView {
    items: YunyiUsageItemView[];
    fetched_at_ms: number;
}

export type HoverMode = "click_through" | "hover_hint" | "interactive";

export interface HoverModePayload {
    mode: HoverMode;
}

export interface YunyiErrorPayload {
    message: string;
    at_ms: number;
}
