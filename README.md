# @tradejs/strategy-head-and-shoulders

HeadAndShoulders looks for three peaks with a higher peak in the middle. It
looks for a short entry when price breaks the line joining the two lows
between those peaks. Long entries can be enabled for the inverse pattern.

[See examples and configuration in the TradeJS Marketplace](https://tradejs.dev/marketplace/head-and-shoulders).

> **[Trading risks](https://docs.tradejs.dev/introduction/trading-risks)**
>
> Strategy signals and settings do not constitute investment advice.
> Backtests simulate trades on historical data and cannot guarantee future returns.
> You can lose your entire trading capital. Leverage magnifies losses.
> Software errors and connection or exchange failures can disrupt automated orders.
> You are responsible for your settings, risk limits and trading decisions.

## Strategy overview

`HeadAndShoulders` detects bearish head-and-shoulders and optional bullish
inverse formations from pivots. It checks shoulder symmetry, head prominence,
neckline slope, prior trend, and pattern age, then supports breakout,
close-acceptance, or retest entries with height-based risk geometry.

When deterministic `AI_MODE: "gate"` is enabled, the strategy-local gate
evaluates SHORT setups from candle-wick and alt-basket breadth context and LONG
setups from point-of-control distance and adaptive-channel slope. Missing
required gate features fail closed.

## Logic at a glance

![HeadAndShoulders strategy logic](https://raw.githubusercontent.com/TradeJS-Dev/TradeJS-Strategy-HeadAndShoulders/main/docs/strategy-logic.svg)

## Signal on an example chart

This bearish example identifies the two shoulders, prominent head, fitted neckline, and the accepted breakdown that releases a SHORT signal.

![HeadAndShoulders signal on an illustrative ticker chart](https://raw.githubusercontent.com/TradeJS-Dev/TradeJS-Strategy-HeadAndShoulders/main/docs/signal-example.svg)

The illustration is schematic, not market data. Exact thresholds, confirmation
rules, and risk parameters come from the active TradeJS strategy config.

## Optional entry filter

Set `HEADSHOULDERS_FILTER_RANGE_EDGE` to `true` to apply the filter after the existing entry gate. The default is `false`. Use the high and low of the 96 closed M15 candles preceding the signal. Skip longs above 90% of that range and shorts below 10%. The decision candle sets the entry location and stays outside the measured range. The boundary itself remains eligible.

When enabled, the filter requires a TradeJS host that provides contiguous `previousCandles` to the entry hook. Missing history, a different interval or an older host blocks new entries. Exits remain available. The packaged launch report covers a retrospective comparison and its uncertainty.

## Install

```bash
yarn add @tradejs/strategy-head-and-shoulders
```

Register the package in `tradejs.config.ts`:

```ts
import { defineConfig } from "@tradejs/core/config";

export default defineConfig({
  strategies: ["@tradejs/strategy-head-and-shoulders"],
});
```

The package exports `strategyEntries` for the TradeJS plugin loader together
with its strategy definitions, manifests, default configs, and public AI/ML
adapters. Strategy implementation changes are released from this repository,
independently of the TradeJS engine.

## Development

```bash
yarn install --immutable
yarn checks
```

Publishing is beta-first and delegated to the pinned
`TradeJS-Workflows@v1` reusable workflow. A relevant push publishes a unique
prerelease and moves the npm `beta` tag only after the repository checks pass
and the published tarball imports successfully in a clean npm consumer. The
current verified beta is promoted to one stable `latest`
release by the weekly automation; production never consumes prereleases.

Keywords: ai, claude, codex.

## Runtime host contract

All `@tradejs/*` runtime packages are peer dependencies. The consuming TradeJS Project owns their exact installed versions and package manifest, so this package never loads a hidden nested engine, types package, indicator package, or Strategy Kit. Repository builds use matching dev dependencies only.
