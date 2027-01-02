import { renderToStaticMarkup } from "react-dom/server";
import { beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("zustand", () => import("../../../../test/zustandSnapshot"));

import { detailOf, OPEN_RESULT } from "../../../../store/fixture";
import { useIssuesStore } from "../../../../store/issuesStore";
import { resetSession, session } from "../../../../store/sessionFixture";
import { damagedPart } from "../../../../test/builders";
import { shown } from "../../../../test/elements";
import { HyperlaneSection } from "./Hyperlanes";

beforeEach(resetSession);

describe("the lanes of a system", () => {
  it("name a damaged system at the far end, which leads nowhere and keeps its lane", async () => {
    await session().openSave(OPEN_RESULT.path);
    useIssuesStore.setState({ issues: [damagedPart("galactic_object 24", "Elgerot #24")] });
    const neighbours = [
      { id: 24, name_key: "", length: 31, bridge: false, distance: null },
      { id: 25, name_key: "", length: 12, bridge: false, distance: null },
    ];
    const detail = { ...detailOf(1), neighbours };
    const html = renderToStaticMarkup(<HyperlaneSection detail={detail} />);
    expect(shown(html)).toContain("Length Distance Elgerot #24 (damaged) 31 — #25 12 —");
    expect(html).not.toContain("ins-lane-cut");
    expect(html).not.toContain("Jump to");
  });
});
