import { filterEntry } from "../entryFilter";
import { strategyEntries } from "../../index";
const entry = strategyEntries[0];
function decide(
  direction: "LONG" | "SHORT",
  price: number,
  options: {
    enabled?: boolean;
    gap?: boolean;
    missing?: boolean;
    interval?: string;
    stale?: boolean;
  } = {},
) {
  const time = 100 * 900000;
  const config = entry.parseConfig({
    HEADSHOULDERS_FILTER_RANGE_EDGE: options.enabled ?? true,
  });
  const params = {
    ctx: { strategyConfig: { ...config, INTERVAL: options.interval ?? "15" } },
    entry: { context: { direction } },
    market: {
      candle: { timestamp: time, close: price, high: 10000, low: 1 },
      btcCandle: {
        close: price,
        timestamp: time - (options.stale ? 900000 : 0),
      },
    },
    previousCandles: options.missing
      ? undefined
      : (series: string, count: number) => {
          expect([series, count]).toEqual(["symbol", 96]);
          return Array.from({ length: count }, (_, i) => ({
            timestamp:
              time - (count - i) * 900000 + (options.gap && i === 1 ? 1 : 0),
            close: i === 0 ? 100 : 111,
            low: 100,
            high: 200,
          }));
        },
  };
  expect(entry.manifest.hooks?.beforeEntryGate).toBe(filterEntry);
  return filterEntry(params as Parameters<typeof filterEntry>[0]);
}
test("optional, strict and closed on unavailable data", () => {
  expect(entry.parseConfig({}).HEADSHOULDERS_FILTER_RANGE_EDGE).toBe(false);
  expect(() =>
    entry.parseConfig({ HEADSHOULDERS_FILTER_RANGE_EDGE: "yes" }),
  ).toThrow();
  expect(
    decide("LONG", 100, { enabled: false, missing: true }),
  ).toBeUndefined();
  for (const opt of [{ gap: true }, { missing: true }, { interval: "60" }])
    expect(decide("LONG", 100, opt)?.allow).toBe(false);
  expect(decide("SHORT", Number.NaN)?.allow).toBe(false);
});

test("uses only the previous 96 bars and preserves the strict directional boundary", () => {
  expect(decide("LONG", 191)?.reason).toBe("PRIOR_DAY_RANGE_EDGE");
  expect(decide("SHORT", 109)?.reason).toBe("PRIOR_DAY_RANGE_EDGE");
  expect(decide("LONG", 190)).toBeUndefined();
  expect(decide("SHORT", 110)).toBeUndefined();
  expect(decide("SHORT", 220)).toBeUndefined();
  expect(decide("LONG", 80)).toBeUndefined();
  expect(decide("LONG", 201)?.allow).toBe(false);
});
