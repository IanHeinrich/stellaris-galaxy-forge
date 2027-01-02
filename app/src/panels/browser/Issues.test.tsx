import { renderToStaticMarkup } from "react-dom/server";
import { beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("zustand", () => import("../../test/zustandSnapshot"));

import { Issues } from "./Issues";
import { OPEN_RESULT } from "../../store/fixture";
import { useFileSessionStore } from "../../store/fileSessionStore";
import { useIssuesStore } from "../../store/issuesStore";
import { resetSession, session } from "../../store/sessionFixture";
import { appIssue, damagedPart } from "../../test/builders";
import { buttonIn, elements, shown } from "../../test/elements";
import { mockedIpc } from "../../test/ipc";
import { msg } from "../../lib/i18n";

const EMPIRE = damagedPart("country 0", "Red Giant Empire #0");
const FLEET = damagedPart("fleet 42", "TJell Corsairs #42", { systems: [2] });
const PLACELESS = damagedPart("galactic_object 1", "Elgerot #1", {
  systems: [1],
  message: msg("validation.entry_skipped.position", {
    entry: "Elgerot #1",
    at: "galactic_object 1",
    detail: "coordinate.x is not a number",
  }),
});
const AT_CENTRE =
  "A system with a damaged position is shown at the galaxy's centre. Move it to give it a new position.";

const text = () => shown(renderToStaticMarkup(<Issues />));

beforeEach(resetSession);

async function openWith(issues: ReturnType<typeof appIssue>[]) {
  mockedIpc.openDocument.mockResolvedValue({ ...OPEN_RESULT, issues });
  await session().openSave(OPEN_RESULT.path);
  useIssuesStore.getState().setFilter("all");
}

describe("the damaged parts in the Issues tab", () => {
  it("come first, each named by its message, and lead only to what is on the map", async () => {
    const isolated = [1, 2, 3].map((system) => appIssue({ systems: [system] }));
    await openWith([...isolated, EMPIRE, FLEET]);
    const heads = elements(<Issues />)
      .filter((el) => (el.props as { className?: string }).className === "browser-title")
      .map((el) => shown(renderToStaticMarkup(el)));
    expect(heads).toEqual(["Part of the save is damaged", "System with no hyperlanes"]);

    expect(text()).toContain("Red Giant Empire #0 is damaged");
    expect(text()).not.toContain("byte 36");
    expect(buttonIn(<Issues />, "Red Giant Empire #0 is damaged")!.props.disabled).toBe(true);
    expect(buttonIn(<Issues />, "TJell Corsairs #42 is damaged")!.props.disabled).toBe(false);
  });

  it("say how to place a system only when one has no position", async () => {
    await openWith([EMPIRE]);
    expect(text()).not.toContain(AT_CENTRE);
    await openWith([EMPIRE, PLACELESS]);
    expect(text()).toContain("Elgerot #1 has a damaged position");
    expect(text()).toContain(AT_CENTRE);
  });
});

describe("the button that fixes an issue", () => {
  const FIXES = [
    ["disconnected", [], "Join islands"],
    ["fe_zone_no_automatic", [], "Fit zones…"],
    ["header_empire_count", [], "Update counts"],
    ["reserved_spawns_missing", [], "Subscribe ↗"],
    ["fe_link_isolated", [1], "Use nearest systems"],
    ["fe_link_dangling", [1], "Unlink"],
    ["marauder_bases_missing", [1], "Add the outposts"],
    ["bypass_slot_shared", [1, 2], "Renumber"],
  ] as const;

  /** The text of each fix button shown. */
  const fixes = () =>
    elements(<Issues />)
      .filter((el) => (el.props as { className?: string }).className === "browser-fix")
      .map((el) => shown(renderToStaticMarkup(el)).trim());

  it("is offered for each kind of issue that has one, and for no other", async () => {
    await openWith([]);
    for (const [code, systems, label] of FIXES) {
      useIssuesStore.setState({ issues: [{ ...appIssue(), code, systems: [...systems] }] });
      expect(fixes(), code).toEqual([label]);
    }
    await openWith([appIssue({ code: "system_isolated", systems: [1] })]);
    expect(fixes()).toEqual([]);
  });

  it("is left out where the issue names no system for it to work on, or the save doesn't allow it", async () => {
    await openWith([
      appIssue({ code: "marauder_bases_missing", systems: [] }),
      appIssue({ code: "bypass_slot_shared", systems: [1] }),
    ]);
    expect(fixes()).toEqual([]);

    await openWith([appIssue({ code: "bypass_slot_shared", systems: [1, 2] })]);
    const { capabilities } = OPEN_RESULT;
    useFileSessionStore.setState({ capabilities: { ...capabilities, wormhole_pairs: false } });
    expect(fixes()).toEqual([]);
  });
});
