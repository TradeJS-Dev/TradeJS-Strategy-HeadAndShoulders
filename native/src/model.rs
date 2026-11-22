use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "UPPERCASE")]
pub(super) enum Direction {
    Long,
    Short,
}

#[derive(Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum PatternKind {
    HeadAndShoulders,
    InverseHeadAndShoulders,
}

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum EntryMode {
    Breakout,
    CloseAcceptance,
    Retest,
}

#[derive(Clone, Copy, Serialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum EntryStage {
    Breakout,
    CloseAccepted,
    RetestHeld,
}

#[derive(Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum PivotKind {
    High,
    Low,
}

#[derive(Clone, Copy)]
pub(super) struct Candle {
    pub timestamp: f64,
    pub open: f64,
    pub high: f64,
    pub low: f64,
    pub close: f64,
    pub volume: f64,
}

#[derive(Clone, Copy, Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Pivot {
    pub timestamp: f64,
    pub index: i64,
    pub value: f64,
    pub kind: PivotKind,
    pub atr: Option<f64>,
    pub prior_move_atr: Option<f64>,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Pattern {
    pub setup_id: String,
    pub kind: PatternKind,
    pub direction: Direction,
    pub entry_mode: EntryMode,
    pub entry_stage: EntryStage,
    pub pivots: [Pivot; 5],
    pub neckline: f64,
    pub neckline_slope_per_bar: f64,
    pub target_price: f64,
    pub stop_loss_price: f64,
    pub head_height: f64,
    pub head_height_pct: f64,
    pub head_height_atr: f64,
    pub shoulder_difference_pct: f64,
    pub left_head_prominence_ratio: f64,
    pub right_head_prominence_ratio: f64,
    pub pattern_duration_bars: i64,
    pub pattern_symmetry_ratio: f64,
    pub pattern_age_bars: i64,
    pub neckline_slope_ratio: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wide_context_isolation_ratio: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wide_context_bars: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wide_context_start_timestamp: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wide_context_competing_extreme: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub textbook_temporal_leg_balance_ratio: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub textbook_shoulder_lobe_balance_ratio: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub textbook_min_shoulder_lobe_height_ratio: Option<f64>,
    pub prior_move_atr: Option<f64>,
    pub breakout_distance_pct: f64,
    pub breakout_distance_atr: f64,
    pub breakout_distance_height_ratio: f64,
    pub breakout_delay_bars: i64,
    pub breakout_crossed_on_signal_bar: bool,
    pub breakout_timestamp: f64,
    pub confirmation_bars: i64,
    pub confirmation_body_atr: Option<f64>,
    pub confirmation_close_location: Option<f64>,
    pub confirmation_volume_rel: Option<f64>,
    pub timestamp: f64,
    pub close: f64,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Options {
    pub pivot_lookback: i64,
    pub shoulder_tolerance_pct: f64,
    pub min_head_prominence_ratio: f64,
    pub target_height_pct_long: f64,
    pub target_height_pct_short: f64,
    pub stop_buffer_height_pct: f64,
    pub min_head_height_pct: f64,
    pub min_head_height_atr: f64,
    pub atr_period: i64,
    pub min_pattern_bars: i64,
    pub max_pattern_bars: i64,
    pub min_pattern_symmetry_ratio: f64,
    pub max_neckline_slope_ratio: f64,
    pub max_pattern_age_bars: i64,
    pub require_wide_context_isolation: bool,
    pub require_textbook_geometry: bool,
    pub prior_trend_lookback: i64,
    pub max_prior_move_atr: f64,
    pub min_breakout_distance_atr: f64,
    pub max_breakout_distance_height_ratio: f64,
    pub max_breakout_distance_pct: f64,
    pub max_breakout_delay_bars: i64,
    pub require_breakout_cross: bool,
    pub entry_mode: EntryMode,
    pub confirmation_max_bars: i64,
    pub min_confirmation_body_atr: f64,
    pub max_confirmation_close_location: f64,
    pub confirmation_volume_period: i64,
    pub min_confirmation_volume_rel: f64,
    pub retest_max_bars: i64,
    pub retest_tolerance_atr: f64,
}
