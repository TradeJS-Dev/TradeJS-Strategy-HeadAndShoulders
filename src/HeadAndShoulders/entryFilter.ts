import type {
  KlineChartItem,
  StrategyHookBeforeEntryGateContext,
  StrategyHookGateResult,
} from "@tradejs/types";

// Older hosts omit the callback. Keep the default path unchanged and fail
// closed when the operator explicitly requires this context.
type GateInput = Pick<
  StrategyHookBeforeEntryGateContext,
  "ctx" | "market" | "entry"
> & {
  previousCandles?: (
    series: "symbol" | "btc",
    count: number,
  ) => readonly KlineChartItem[];
};

export function filterEntry({
  ctx,
  market,
  entry,
  previousCandles,
}: GateInput): StrategyHookGateResult | undefined {
  if (ctx.strategyConfig.HEADSHOULDERS_FILTER_RANGE_EDGE !== true) return;
  const unavailable = { allow: false, reason: "FILTER_HISTORY_UNAVAILABLE" };
  if (ctx.strategyConfig.INTERVAL !== "15") return unavailable;
  const direction = entry.context.direction;
  const time = market.candle.timestamp;
  const prior = previousCandles?.("symbol", 96);
  if (
    prior?.length !== 96 ||
    !prior.every((bar, i) => bar.timestamp === time - (96 - i) * 900000)
  )
    return unavailable;

  const close = market.candle.close;
  if (
    !Number.isFinite(close) ||
    close <= 0 ||
    !prior.every(
      (b) =>
        Number.isFinite(b.high) &&
        Number.isFinite(b.low) &&
        b.low > 0 &&
        b.high >= b.low,
    )
  )
    return unavailable;
  const high = Math.max(...prior.map((b) => b.high));
  const low = Math.min(...prior.map((b) => b.low));
  const location = (close - low) / (high - low + 1e-14);
  if ((direction === "LONG" ? location : 1 - location) > 0.9)
    return { allow: false, reason: "PRIOR_DAY_RANGE_EDGE" };
}
