import { renderToStaticMarkup } from "react-dom/server";
import { beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../../../api/ipc");
vi.mock("../../../api/events");
vi.mock("../../useTextureUrl", () => ({ useTextureUrl: () => undefined }));
vi.mock("react", async () => (await import("../../../test/hookHost")).hostedReact());
vi.mock("zustand", () => import("../../../test/zustandSnapshot"));

import type { ComponentProps } from "react";
import { useEntityStore } from "../../../store/entityStore";
import { leaderView, name } from "../../../test/builders";
import { lastDrawn } from "../../../test/drawn";
import { shown } from "../../../test/elements";
import { hookHost } from "../../../test/hookHost";
import { FilterField } from "../../parts";
import { LeadersBlock } from "./LeadersBlock";

const EMPIRE = 7;
const OTHERS = Array.from({ length: 20 }, (_, i) =>
  leaderView({ id: 100 + i, name: name(`HUM1_CHR_Other${i}`), class: "commander" }),
);
const RULER = leaderView({
  id: 1,
  name: name("HUM1_CHR_Linntyla"),
  class: "official",
  ruler: true,
});
const SCIENTIST = leaderView({ id: 2, posting: { kind: "army", id: 4, name: null } });
const ENVOY = leaderView({ id: 3, name: name("HUM1_CHR_Monnobaki"), class: "envoy" });

beforeEach(() => {
  useEntityStore.setState({
    ...useEntityStore.getInitialState(),
    leaders: new Map([[EMPIRE, [RULER, SCIENTIST, ...OTHERS, ENVOY]]]),
  });
});

describe("the filter of an empire's leaders", () => {
  it.each([
    ["their name", " linn", "Linntyla"],
    ["their class", "SCIENTIST", "Haghonon"],
    ["their office", "ruler", "Linntyla"],
    ["their posting", "army", "Haghonon"],
    ["an envoy's name, outside the folded group", "monno", "Monnobaki"],
  ])("leaves the leaders who match by %s", (_, query, left) => {
    const host = hookHost(() => renderToStaticMarkup(<LeadersBlock country={EMPIRE} />));
    expect(shown(host.render())).toContain("Envoys 1");

    const filter = lastDrawn((el) => el.type === FilterField, "the filter");
    (filter as ComponentProps<typeof FilterField>).onChange(query);
    const html = host.render();
    expect(html.match(/class="ins-leader-level"/g)).toHaveLength(1);
    expect(shown(html)).toContain(left);
    expect(shown(html).includes("Level")).toBe(left !== "Monnobaki");
    expect(shown(html)).not.toContain("Envoys");
  });

  it("says so when none does", () => {
    const host = hookHost(() => renderToStaticMarkup(<LeadersBlock country={EMPIRE} />));
    host.render();
    const filter = lastDrawn((el) => el.type === FilterField, "the filter");
    (filter as ComponentProps<typeof FilterField>).onChange("nobody");
    expect(shown(host.render())).toContain("No leader matches");
  });
});
