import { renderToStaticMarkup } from "react-dom/server";
import { beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("zustand", () => import("../../test/zustandSnapshot"));

import type { ScenarioProfile } from "../../generated/ScenarioProfile";
import { useFileSessionStore } from "../../store/fileSessionStore";
import { usePaintModStore } from "../../store/file/paintModStore";
import {
  NEVER_WARN,
  NEVER_WARN_WHY,
  OPEN_PAINT_MOD_OFF,
  PAINT_MOD_NOT_ENABLED,
} from "../../lib/scenario/paintCopy";
import { paintModView, scenarioListing } from "../../test/builders";
import { buttonIn, buttons, shown } from "../../test/elements";
import { OpenScenarioDialog } from "./OpenScenarioDialog";
import { t } from "../../lib/i18n";

const resolve = vi.fn<(profile: ScenarioProfile | null) => void>();

describe("opening a scenario file", () => {
  const dialog = () => renderToStaticMarkup(<OpenScenarioDialog />);
  const ask = (kind: "not_for_paint" | "paint_mod_off") =>
    useFileSessionStore.setState({
      scenarioPrompt: { path: scenarioListing().path, kind, forPaint: false, resolve },
    });

  beforeEach(() => {
    resolve.mockReset();
    useFileSessionStore.setState({ ...useFileSessionStore.getInitialState() });
    usePaintModStore.setState({ known: true, paintMod: paintModView({ enabled: false }) });
  });

  it("shows nothing while no scenario is waiting", () => {
    expect(dialog()).toBe("");
  });

  it("asks about a scenario that isn't for Paint a Galaxy, with a way to stop asking", () => {
    ask("not_for_paint");
    expect(shown(dialog())).toContain("Open a.txt for the Paint a Galaxy mod?");
    expect(shown(dialog())).toContain(t(NEVER_WARN));
    expect(shown(dialog())).not.toContain(t(NEVER_WARN_WHY).split(".")[0]);
    expect(buttons(dialog())).toEqual(["Cancel", "Open as it is", "Open for the mod"]);
  });

  it.each([
    ["Cancel", null],
    ["Open as it is", "plain"],
    ["Open for the mod", "paint_a_galaxy"],
  ])("%s answers %s", (label, profile) => {
    ask("not_for_paint");
    buttonIn(<OpenScenarioDialog />, label)!.props.onClick();
    expect(resolve).toHaveBeenCalledExactlyOnceWith(profile);
    expect(usePaintModStore.getState().warnNotForPaint).toBe(true);
  });

  it("warns that the mod a Paint a Galaxy scenario needs is off, and offers no way to stop warning", () => {
    ask("paint_mod_off");
    expect(shown(dialog())).toContain(t(OPEN_PAINT_MOD_OFF));
    expect(shown(dialog())).toContain(t(PAINT_MOD_NOT_ENABLED));
    expect(shown(dialog())).not.toContain(t(NEVER_WARN));
    expect(buttons(dialog())).toEqual(["Cancel", "Open"]);
  });
});
