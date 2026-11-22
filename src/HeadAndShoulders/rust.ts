import type { Candle } from "@tradejs/types";
import { createHeadAndShouldersCoreWithDetector } from "./core";
import type { HeadAndShouldersConfig } from "./config";
import { HeadAndShouldersStrategyDefinition } from "./strategy";
import {
  getHeadAndShouldersDetectorOptions,
  type HeadAndShouldersPattern,
  type HeadAndShouldersRuntimeState,
} from "./engine";

// Load the platform-specific addon at the Node entry point that opts in.
export interface HeadAndShouldersNativeAddon {
  HeadAndShouldersDetector: new (options: string) => {
    next(
      timestamp: number,
      open: number,
      high: number,
      low: number,
      close: number,
      volume: number,
    ): string | null;
    snapshot(): string;
    scan(candles: Float64Array): string;
  };
}

export const packHeadAndShouldersCandles = (candles: readonly Candle[]) => {
  const packed = new Float64Array(candles.length * 6);
  for (const [index, candle] of candles.entries()) {
    const offset = index * 6;
    packed[offset] = Number(candle.timestamp);
    packed[offset + 1] = Number(candle.open);
    packed[offset + 2] = Number(candle.high);
    packed[offset + 3] = Number(candle.low);
    packed[offset + 4] = Number(candle.close);
    packed[offset + 5] = Number(candle.volume);
  }
  return packed;
};

export const createHeadAndShouldersRustDetector = (
  addon: HeadAndShouldersNativeAddon,
  config: HeadAndShouldersConfig,
) =>
  new addon.HeadAndShouldersDetector(
    JSON.stringify(getHeadAndShouldersDetectorOptions(config)),
  );

export const createHeadAndShouldersRustCore = (
  addon: HeadAndShouldersNativeAddon,
) =>
  createHeadAndShouldersCoreWithDetector(({ config, initialCandles = [] }) => {
    const detector = createHeadAndShouldersRustDetector(addon, config);
    detector.scan(packHeadAndShouldersCandles(initialCandles));
    return {
      next: (candle) => {
        const pattern = detector.next(
          Number(candle.timestamp),
          Number(candle.open),
          Number(candle.high),
          Number(candle.low),
          Number(candle.close),
          Number(candle.volume),
        );
        return {
          pattern: pattern
            ? (JSON.parse(pattern) as HeadAndShouldersPattern)
            : null,
        };
      },
      getState: () =>
        JSON.parse(detector.snapshot()) as HeadAndShouldersRuntimeState,
    };
  });

export const createHeadAndShouldersRustStrategy = (
  addon: HeadAndShouldersNativeAddon,
  name = "HeadAndShouldersRust",
): typeof HeadAndShouldersStrategyDefinition => ({
  ...HeadAndShouldersStrategyDefinition,
  manifest: { ...HeadAndShouldersStrategyDefinition.manifest, name },
  createCore: createHeadAndShouldersRustCore(addon),
});
