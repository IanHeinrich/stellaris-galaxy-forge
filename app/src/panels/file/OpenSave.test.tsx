import { renderToStaticMarkup } from "react-dom/server";
import { beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("zustand", () => import("../../test/zustandSnapshot"));
vi.mock("../useTextureUrl", () => ({ useTextureUrl: vi.fn(() => undefined) }));

import type { CampaignListing } from "../../generated/CampaignListing";
import { useFileSessionStore } from "../../store/fileSessionStore";
import { useGameDataStore } from "../../store/gameDataStore";
import { useLayoutStore } from "../../store/app/layoutStore";
import { PAINT_CHECK } from "../../lib/scenario/paintCopy";
import { useOpenScreenStore } from "../../store/file/openScreenStore";
import { useRecentsStore, type RecentDoc } from "../../store/file/recentsStore";
import { drawnBy, lastDrawn } from "../../test/drawn";
import { buttons, shown } from "../../test/elements";
import { saveFile, scenarioListing } from "../../test/builders";
import { OpenSave } from "./OpenSave";

beforeEach(() => {
  useFileSessionStore.setState({ ...useFileSessionStore.getInitialState() });
  useGameDataStore.setState({ ...useGameDataStore.getInitialState(), status: "ready" });
  useLayoutStore.setState({ ...useLayoutStore.getInitialState() });
  useRecentsStore.setState({ recents: [] });
  useOpenScreenStore.setState({ ...useOpenScreenStore.getInitialState() });
});

describe("the open screen's footer", () => {
  it("carries New scenario and Browse as buttons, and names no keys", () => {
    const html = renderToStaticMarkup(<OpenSave modal={false} />);
    const foot = html.slice(html.indexOf("dialog-foot"));
    expect(buttons(foot)).toEqual(["New scenario…", "Browse…", "Details", "Open"]);
    expect(shown(html).match(/Browse…/g)).toHaveLength(1);
    expect(shown(foot)).not.toMatch(/Enter|Ctrl|↵|⇧/);
    expect(shown(html)).not.toContain(PAINT_CHECK);
  });

  it("opens the details as a sheet the player can put away, for a window with no room beside", () => {
    expect(renderToStaticMarkup(<OpenSave modal={false} />)).not.toContain("open-details sheet");
    useOpenScreenStore.setState({ sheet: true });
    const html = renderToStaticMarkup(<OpenSave modal={false} />);
    expect(html).toContain('class="open-details sheet"');
    expect(html).toContain('title="Close (Esc)"');
    expect(html).toMatch(/aria-expanded="true"[^>]*>Details</);
  });

  it("offers Open as scenario only while a save is selected", () => {
    const recent: RecentDoc = {
      kind: "save",
      path: saveFile().path,
      title: "Terran Federation",
      subtitle: "",
      openedAt: 5,
    };
    useRecentsStore.setState({ recents: [recent] });
    expect(renderToStaticMarkup(<OpenSave modal={false} />)).toContain("Open as scenario");

    useOpenScreenStore.setState({ tab: "scenarios", scenarios: [scenarioListing()] });
    expect(renderToStaticMarkup(<OpenSave modal={false} />)).not.toContain("Open as scenario");
  });
});

const CAMPAIGN: CampaignListing = {
  dir: "C:/saves/terran_1",
  name: "terran_1",
  empire: "Terran Federation",
  file_names: ["2300.01.01.sav"],
  newest: 5,
  meta: null,
  cloud: false,
};

describe("Left and Right on a campaign", () => {
  const press = (key: string) => {
    drawnBy(() => renderToStaticMarkup(<OpenSave modal={false} />));
    const { onKeyDown } = lastDrawn(({ props }) => props.className === "open-frame", "the frame");
    const preventDefault = vi.fn();
    const e = { key, target: null, currentTarget: {}, preventDefault };
    (onKeyDown as (e: unknown) => void)(e);
    return preventDefault.mock.calls.length > 0;
  };

  it("open and close it, but move the caret while there is a filter to edit", () => {
    const expand = vi.fn();
    useOpenScreenStore.setState({
      tab: "saves",
      campaigns: [CAMPAIGN],
      selected: null,
      expand,
    });
    expect(press("ArrowRight")).toBe(true);
    expect(expand).toHaveBeenCalledOnce();

    useOpenScreenStore.setState({ filter: "terran" });
    expect(press("ArrowRight")).toBe(false);
    expect(press("ArrowLeft")).toBe(false);
    expect(expand).toHaveBeenCalledOnce();
  });
});
