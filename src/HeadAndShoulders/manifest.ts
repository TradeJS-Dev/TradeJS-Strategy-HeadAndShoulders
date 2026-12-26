import { filterEntry } from "./entryFilter";
import { StrategyManifest } from "@tradejs/types";
import { headAndShouldersAiAdapter } from "./adapters/ai";

export const headAndShouldersManifest: StrategyManifest = {
  name: "HeadAndShoulders",
  hooks: { beforeEntryGate: filterEntry },
  aiAdapter: headAndShouldersAiAdapter,
};
