use std::collections::VecDeque;

use serde::Serialize;

use crate::model::*;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Pending {
    setup_id: String,
    mode: EntryMode,
    stage: &'static str,
    breakout_index: i64,
    pattern: Pattern,
}

#[derive(Serialize)]
pub(super) struct Snapshot<'a> {
    pattern: &'a Option<Pattern>,
    pending: &'a Option<Pending>,
    pivots: &'a VecDeque<Pivot>,
}

pub(super) struct Detector {
    options: Options,
    capacity: i64,
    index: i64,
    candles: VecDeque<Candle>,
    pivots: VecDeque<Pivot>,
    pending: Option<Pending>,
    pattern: Option<Pattern>,
    consumed: VecDeque<String>,
}

fn ratio(left: f64, right: f64) -> f64 {
    let largest = left.max(right);
    if largest > 0.0 {
        left.min(right) / largest
    } else {
        0.0
    }
}

fn line_value(left: Pivot, right: Pivot, index: i64) -> f64 {
    let duration = right.index - left.index;
    if duration <= 0 {
        return left.value;
    }
    left.value + ((right.value - left.value) / duration as f64) * (index - left.index) as f64
}

fn beyond(long: bool, close: f64, neckline: f64, minimum: f64) -> bool {
    if long {
        close >= neckline + minimum
    } else {
        close <= neckline - minimum
    }
}

impl Detector {
    pub fn new(options: Options) -> Self {
        let mut capacity = [
            options.pivot_lookback * 2 + 1,
            options.atr_period + 1,
            options.prior_trend_lookback + options.pivot_lookback + 1,
            options.confirmation_volume_period + 1,
        ]
        .into_iter()
        .max()
        .unwrap();
        if options.require_wide_context_isolation || options.require_textbook_geometry {
            capacity = capacity.max(
                options.max_pattern_age_bars
                    + options.max_pattern_bars
                    + options.pivot_lookback
                    + 1,
            );
        }
        Self {
            options,
            capacity,
            index: -1,
            candles: VecDeque::new(),
            pivots: VecDeque::with_capacity(21),
            pending: None,
            pattern: None,
            consumed: VecDeque::with_capacity(65),
        }
    }

    pub fn snapshot(&self) -> Snapshot<'_> {
        Snapshot {
            pattern: &self.pattern,
            pending: &self.pending,
            pivots: &self.pivots,
        }
    }

    fn first_index(&self) -> i64 {
        self.index + 1 - self.candles.len() as i64
    }

    fn get(&self, index: i64) -> Option<&Candle> {
        self.candles
            .get(usize::try_from(index - self.first_index()).ok()?)
    }

    fn atr(&self, end: i64) -> Option<f64> {
        let start = (self.first_index() + 1).max(end - self.options.atr_period + 1);
        let mut sum = 0.0;
        let mut count = 0;
        for index in start..=end {
            let candle = self.get(index)?;
            let previous = self.get(index - 1)?;
            if candle.high.is_finite() && candle.low.is_finite() && previous.close.is_finite() {
                sum += (candle.high - candle.low)
                    .max((candle.high - previous.close).abs())
                    .max((candle.low - previous.close).abs());
                count += 1;
            }
        }
        (count > 0).then(|| sum / f64::from(count))
    }

    fn confirmed_pivot(&self) -> Option<Pivot> {
        let lookback = self.options.pivot_lookback;
        let index = self.index - lookback;
        let candidate = self.get(index)?;
        if index - lookback < self.first_index()
            || !candidate.high.is_finite()
            || !candidate.low.is_finite()
        {
            return None;
        }
        let mut all_lower = true;
        let mut all_higher = true;
        let mut some_lower = false;
        let mut some_higher = false;
        for other_index in index - lookback..=self.index {
            if other_index == index {
                continue;
            }
            let other = self.get(other_index)?;
            all_lower &= candidate.high >= other.high;
            all_higher &= candidate.low <= other.low;
            some_lower |= candidate.high > other.high;
            some_higher |= candidate.low < other.low;
        }
        let high = all_lower && some_lower;
        let low = all_higher && some_higher;
        if high == low {
            return None;
        }
        let atr = self.atr(index);
        let prior_move_atr = self
            .get(index - self.options.prior_trend_lookback)
            .filter(|prior| prior.close.is_finite())
            .zip(atr.filter(|value| *value > 0.0))
            .map(|(prior, atr)| {
                if high {
                    (candidate.high - prior.close) / atr
                } else {
                    (prior.close - candidate.low) / atr
                }
            });
        Some(Pivot {
            timestamp: candidate.timestamp,
            index,
            value: if high { candidate.high } else { candidate.low },
            kind: if high {
                PivotKind::High
            } else {
                PivotKind::Low
            },
            atr,
            prior_move_atr,
        })
    }

    fn record_pivot(&mut self, pivot: Pivot) {
        if let Some(latest) = self
            .pivots
            .back_mut()
            .filter(|last| last.kind == pivot.kind)
        {
            let extreme = match pivot.kind {
                PivotKind::High => pivot.value >= latest.value,
                PivotKind::Low => pivot.value <= latest.value,
            };
            if extreme {
                *latest = pivot;
            }
            return;
        }
        self.pivots.push_back(pivot);
        if self.pivots.len() > 20 {
            self.pivots.pop_front();
        }
    }

    fn remember(&mut self, setup_id: String) {
        if self.consumed.contains(&setup_id) {
            return;
        }
        self.consumed.push_back(setup_id);
        if self.consumed.len() > 64 {
            self.consumed.pop_front();
        }
    }

    fn breakout(
        &self,
        candle: Candle,
        prev_close: Option<f64>,
        atr: Option<f64>,
    ) -> Option<Pattern> {
        let options = &self.options;
        let len = self.pivots.len();
        if len < 5 || !candle.close.is_finite() {
            return None;
        }
        // Consecutive pivots always alternate. The final pivot determines which
        // of the two directional checks in the TypeScript detector can match.
        let pivots = std::array::from_fn(|offset| self.pivots[len - 5 + offset]);
        let [left, left_neck, head, right_neck, right] = pivots;
        let long = head.kind == PivotKind::Low;
        let close = candle.close;
        let neckline_at_head = line_value(left_neck, right_neck, head.index);
        let sign = if long { 1.0 } else { -1.0 };
        let head_height = if long {
            neckline_at_head - head.value
        } else {
            head.value - neckline_at_head
        };
        if head_height <= 0.0 {
            return None;
        }
        let head_height_pct = if neckline_at_head != 0.0 {
            (head_height / neckline_at_head.abs()) * 100.0
        } else {
            0.0
        };
        let positive_atr = atr.filter(|value| *value > 0.0);
        let head_height_atr = positive_atr.map_or(0.0, |value| head_height / value);
        let left_head_prominence_ratio = (if long {
            left.value - head.value
        } else {
            head.value - left.value
        }) / head_height;
        let right_head_prominence_ratio = (if long {
            right.value - head.value
        } else {
            head.value - right.value
        }) / head_height;
        let shoulder_difference_pct = ((left.value - right.value).abs() / head_height) * 100.0;
        if head_height_pct < options.min_head_height_pct
            || head_height_atr < options.min_head_height_atr
            || left_head_prominence_ratio < options.min_head_prominence_ratio
            || right_head_prominence_ratio < options.min_head_prominence_ratio
            || shoulder_difference_pct > options.shoulder_tolerance_pct
        {
            return None;
        }

        let pattern_duration_bars = right.index - left.index;
        let left_half = (head.index - left.index) as f64;
        let right_half = (right.index - head.index) as f64;
        let pattern_symmetry_ratio = ratio(left_half, right_half);
        let pattern_age_bars = self.index - left.index;
        let breakout_delay_bars = self.index - right.index;
        let neckline_slope_per_bar =
            (right_neck.value - left_neck.value) / (right_neck.index - left_neck.index) as f64;
        let neckline_slope_ratio = (right_neck.value - left_neck.value).abs() / head_height;
        let prior_move_atr = left.prior_move_atr;
        if pattern_duration_bars < options.min_pattern_bars
            || pattern_duration_bars > options.max_pattern_bars
            || pattern_symmetry_ratio < options.min_pattern_symmetry_ratio
            || neckline_slope_ratio > options.max_neckline_slope_ratio
            || pattern_age_bars > options.max_pattern_age_bars
            || (options.max_breakout_delay_bars > 0
                && breakout_delay_bars > options.max_breakout_delay_bars)
            || (options.max_prior_move_atr > 0.0
                && prior_move_atr.is_none_or(|value| value > options.max_prior_move_atr))
        {
            return None;
        }

        let neckline = line_value(left_neck, right_neck, self.index);
        let distance = (close - neckline).abs();
        let breakout_distance_pct = if neckline != 0.0 {
            (distance / neckline.abs()) * 100.0
        } else {
            0.0
        };
        let breakout_distance_atr = positive_atr.map_or(0.0, |value| distance / value);
        let breakout_distance_height_ratio = distance / head_height;
        if !beyond(long, close, neckline, 0.0)
            || breakout_distance_atr < options.min_breakout_distance_atr
            || (options.max_breakout_distance_height_ratio > 0.0
                && breakout_distance_height_ratio > options.max_breakout_distance_height_ratio)
            || (options.max_breakout_distance_pct > 0.0
                && breakout_distance_pct > options.max_breakout_distance_pct)
        {
            return None;
        }

        let previous_neckline = line_value(left_neck, right_neck, self.index - 1);
        let breakout_crossed_on_signal_bar = prev_close.is_some_and(|previous| {
            if long {
                previous <= previous_neckline && close > neckline
            } else {
                previous >= previous_neckline && close < neckline
            }
        });
        if options.require_breakout_cross && !breakout_crossed_on_signal_bar {
            return None;
        }

        let left_shoulder_neckline = line_value(left_neck, right_neck, left.index);
        let right_shoulder_neckline = line_value(left_neck, right_neck, right.index);
        let shoulders_on_pattern_side = if long {
            left.value < left_shoulder_neckline && right.value < right_shoulder_neckline
        } else {
            left.value > left_shoulder_neckline && right.value > right_shoulder_neckline
        };
        if !shoulders_on_pattern_side {
            return None;
        }

        let (isolation, wide_bars, wide_timestamp, wide_extreme) =
            if options.require_wide_context_isolation || options.require_textbook_geometry {
                let start = left.index - pattern_duration_bars;
                if pattern_duration_bars <= 0 || start < self.first_index() {
                    return None;
                }
                let mut extreme = if long {
                    f64::INFINITY
                } else {
                    f64::NEG_INFINITY
                };
                for index in start..=self.index {
                    if index == head.index {
                        continue;
                    }
                    let bar = self.get(index)?;
                    let value = if long { bar.low } else { bar.high };
                    if !value.is_finite() {
                        return None;
                    }
                    extreme = if long {
                        extreme.min(value)
                    } else {
                        extreme.max(value)
                    };
                }
                let isolation = (if long {
                    extreme - head.value
                } else {
                    head.value - extreme
                }) / head_height;
                if isolation < 0.0 {
                    return None;
                }
                (
                    Some(isolation),
                    Some(self.index - start + 1),
                    Some(self.get(start)?.timestamp),
                    Some(extreme),
                )
            } else {
                (None, None, None, None)
            };
        let (temporal, lobe, min_lobe) = if options.require_textbook_geometry {
            let temporal = ratio(
                (left_neck.index - left.index) as f64,
                (head.index - left_neck.index) as f64,
            )
            .min(ratio(
                (right_neck.index - head.index) as f64,
                (right.index - right_neck.index) as f64,
            ));
            let left_lobe = if long {
                left_neck.value - left.value
            } else {
                left.value - left_neck.value
            };
            let right_lobe = if long {
                right_neck.value - right.value
            } else {
                right.value - right_neck.value
            };
            let lobe = ratio(left_lobe, right_lobe);
            let min_lobe = left_lobe.min(right_lobe) / head_height;
            if temporal < 0.35
                || lobe < 0.5
                || min_lobe < 0.2
                || prior_move_atr.is_none_or(|value| value < 0.0)
            {
                return None;
            }
            (Some(temporal), Some(lobe), Some(min_lobe))
        } else {
            (None, None, None)
        };

        let (direction, kind, label, target_height_pct) = if long {
            (
                Direction::Long,
                PatternKind::InverseHeadAndShoulders,
                "inverse_head_and_shoulders",
                options.target_height_pct_long,
            )
        } else {
            (
                Direction::Short,
                PatternKind::HeadAndShoulders,
                "head_and_shoulders",
                options.target_height_pct_short,
            )
        };
        let [a, b, c, d, e] = pivots.map(|pivot| pivot.timestamp);
        let setup_id = format!("{label}:{a}:{b}:{c}:{d}:{e}");
        if self.consumed.contains(&setup_id) {
            return None;
        }
        Some(Pattern {
            setup_id,
            kind,
            direction,
            entry_mode: options.entry_mode,
            entry_stage: EntryStage::Breakout,
            pivots,
            neckline,
            neckline_slope_per_bar,
            target_price: neckline + sign * head_height * (target_height_pct / 100.0),
            stop_loss_price: head.value
                - sign * head_height * (options.stop_buffer_height_pct / 100.0),
            head_height,
            head_height_pct,
            head_height_atr,
            shoulder_difference_pct,
            left_head_prominence_ratio,
            right_head_prominence_ratio,
            pattern_duration_bars,
            pattern_symmetry_ratio,
            pattern_age_bars,
            neckline_slope_ratio,
            wide_context_isolation_ratio: isolation,
            wide_context_bars: wide_bars,
            wide_context_start_timestamp: wide_timestamp,
            wide_context_competing_extreme: wide_extreme,
            textbook_temporal_leg_balance_ratio: temporal,
            textbook_shoulder_lobe_balance_ratio: lobe,
            textbook_min_shoulder_lobe_height_ratio: min_lobe,
            prior_move_atr,
            breakout_distance_pct,
            breakout_distance_atr,
            breakout_distance_height_ratio,
            breakout_delay_bars,
            breakout_crossed_on_signal_bar,
            breakout_timestamp: candle.timestamp,
            confirmation_bars: 0,
            confirmation_body_atr: None,
            confirmation_close_location: None,
            confirmation_volume_rel: None,
            timestamp: candle.timestamp,
            close,
        })
    }

    fn resolve_pending(&mut self, candle: Candle, atr: Option<f64>) -> Option<Pattern> {
        let pending = self.pending.as_ref()?;
        let confirmation_bars = self.index - pending.breakout_index;
        if confirmation_bars < 1
            || [candle.open, candle.high, candle.low, candle.close]
                .iter()
                .any(|value| !value.is_finite())
        {
            return None;
        }
        let mut pattern = pending.pattern.clone();
        let options = &self.options;
        let long = pattern.direction == Direction::Long;
        let invalidated = if long {
            candle.low <= pattern.stop_loss_price
        } else {
            candle.high >= pattern.stop_loss_price
        };
        let retest = pending.mode == EntryMode::Retest;
        let max_bars = if retest {
            options.retest_max_bars
        } else {
            options.confirmation_max_bars
        };
        if invalidated || confirmation_bars > max_bars {
            let expired = self.pending.take()?;
            self.remember(expired.setup_id);
            return None;
        }

        let left_neck = pattern.pivots[1];
        let neckline = left_neck.value
            + pattern.neckline_slope_per_bar * (self.index - left_neck.index) as f64;
        let effective_atr = atr
            .filter(|value| *value > 0.0)
            .unwrap_or(pattern.head_height);
        if !beyond(
            long,
            candle.close,
            neckline,
            effective_atr * options.min_breakout_distance_atr,
        ) {
            return None;
        }
        if retest {
            let tolerance = effective_atr * options.retest_tolerance_atr;
            let extreme = if long { candle.low } else { candle.high };
            if extreme < neckline - tolerance || extreme > neckline + tolerance {
                return None;
            }
        }
        let body = if long {
            candle.close - candle.open
        } else {
            candle.open - candle.close
        };
        let body_atr = if effective_atr > 0.0 {
            body / effective_atr
        } else {
            0.0
        };
        let range = candle.high - candle.low;
        let close_location = if range > 0.0 {
            (if long {
                candle.high - candle.close
            } else {
                candle.close - candle.low
            }) / range
        } else {
            1.0
        };
        if (options.min_confirmation_body_atr > 0.0 && body_atr < options.min_confirmation_body_atr)
            || close_location > options.max_confirmation_close_location
        {
            return None;
        }
        let prior_start = self
            .first_index()
            .max(self.index - options.confirmation_volume_period);
        let mut volume = 0.0;
        let mut count = 0;
        for index in prior_start..self.index {
            let prior = self.get(index)?.volume;
            if prior.is_finite() && prior >= 0.0 {
                volume += prior;
                count += 1;
            }
        }
        let volume_rel = (candle.volume.is_finite() && count > 0 && volume > 0.0)
            .then(|| candle.volume / (volume / f64::from(count)));
        if options.min_confirmation_volume_rel > 0.0
            && volume_rel.is_none_or(|value| value < options.min_confirmation_volume_rel)
        {
            return None;
        }
        let confirmed = self.pending.take()?;
        self.remember(confirmed.setup_id);
        pattern.entry_stage = if retest {
            EntryStage::RetestHeld
        } else {
            EntryStage::CloseAccepted
        };
        pattern.neckline = neckline;
        pattern.confirmation_bars = confirmation_bars;
        pattern.confirmation_body_atr = Some(body_atr);
        pattern.confirmation_close_location = Some(close_location);
        pattern.confirmation_volume_rel = volume_rel;
        pattern.timestamp = candle.timestamp;
        pattern.close = candle.close;
        Some(pattern)
    }

    pub fn next(&mut self, candle: Candle) -> Option<&Pattern> {
        let previous = self.candles.back().copied();
        if previous.is_some_and(|bar| bar.timestamp == candle.timestamp) {
            return self.pattern.as_ref();
        }
        self.index += 1;
        if self.candles.len() as i64 >= self.capacity {
            self.candles.pop_front();
        }
        self.candles.push_back(candle);
        let atr = self.atr(self.index);
        self.pattern = self.resolve_pending(candle, atr);
        if let Some(pivot) = self.confirmed_pivot() {
            self.record_pivot(pivot);
        }
        if self.pattern.is_none() && self.pending.is_none() {
            let prev_close = previous
                .map(|bar| bar.close)
                .filter(|value| value.is_finite());
            if let Some(pattern) = self.breakout(candle, prev_close, atr) {
                let mode = self.options.entry_mode;
                if mode == EntryMode::Breakout {
                    self.remember(pattern.setup_id.clone());
                    self.pattern = Some(pattern);
                } else {
                    self.pending = Some(Pending {
                        setup_id: pattern.setup_id.clone(),
                        mode,
                        stage: if mode == EntryMode::Retest {
                            "retest_pending"
                        } else {
                            "neckline_crossed"
                        },
                        breakout_index: self.index,
                        pattern,
                    });
                }
            }
        }
        self.pattern.as_ref()
    }
}
