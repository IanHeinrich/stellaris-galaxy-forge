import type { ComponentType } from "react";
import type { Capabilities } from "../../generated/Capabilities";
import type { CapabilityFlag } from "../../lib/capabilities";
import { supports } from "../../lib/capabilities";
import type { MessageKey } from "../../lib/i18n";
import type { DockTab } from "../../store/app/layoutStore";
import { Empires } from "../browser/Empires";
import { HistoryPanel } from "../browser/HistoryPanel";
import { Issues } from "../browser/Issues";
import { Points } from "../browser/Points";
import { Watchlist } from "../browser/Watchlist";
import { Inspector } from "../inspector/Inspector";

/** One dock tab: what the strip calls it, what fills the panel, and what the document must support. */
export interface DockTabEntry {
  readonly label: MessageKey;
  /** What the tab strip shows; `label` stays as the tooltip. */
  readonly short: MessageKey;
  readonly component: ComponentType;
  readonly requires?: CapabilityFlag;
}

/** Every dock tab, in the order the strip lists them. */
export const DOCK_TAB_REGISTRY: Record<DockTab, DockTabEntry> = {
  inspector: {
    label: "chrome.dock.inspector",
    short: "chrome.dock.inspector",
    component: Inspector,
  },
  empires: {
    label: "chrome.dock.empires",
    short: "chrome.dock.empires",
    component: Empires,
    requires: "empires",
  },
  poi: {
    label: "chrome.dock.poi",
    short: "chrome.dock.poi_short",
    component: Points,
    requires: "special",
  },
  watchlist: {
    label: "chrome.dock.watchlist",
    short: "chrome.dock.watchlist_short",
    component: Watchlist,
  },
  issues: { label: "chrome.dock.issues", short: "chrome.dock.issues", component: Issues },
  changes: {
    label: "chrome.dock.changes",
    short: "chrome.dock.changes",
    component: HistoryPanel,
  },
};

const ORDER = Object.keys(DOCK_TAB_REGISTRY) as DockTab[];

/** The tabs an open document can answer for, in order. */
export function dockTabsFor(capabilities: Capabilities): DockTab[] {
  return ORDER.filter((tab) => supports(capabilities, DOCK_TAB_REGISTRY[tab].requires));
}
