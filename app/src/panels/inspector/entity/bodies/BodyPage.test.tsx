import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

// The star icons and deposit art come from the map's texture cache, which no test renderer can fill.
vi.mock("../../../useTextureUrl", () => ({ useTextureUrl: () => undefined }));
vi.mock("zustand", () => import("../../../../test/zustandSnapshot"));

import * as ipc from "../../../../api/ipc";
import type { DocumentKind } from "../../../../generated/DocumentKind";
import { SAVE_CAPABILITIES } from "../../../../lib/capabilities";
import { DETAILS_DEBOUNCE_MS } from "../../../../store/batching";
import { bindStores } from "../../../../store/bindStores";
import { useDetailsStore } from "../../../../store/detailsStore";
import { heldPage, usePageStore } from "../../../../store/pages/pageStore";
import { name, planetPage } from "../../../../store/fixture";
import { useFileSessionStore } from "../../../../store/fileSessionStore";
import { useGameDataStore } from "../../../../store/gameDataStore";
import { useInspectorStore } from "../../../../store/inspectorStore";
import { bodyLayout, dayOneFlags } from "../../../../test/builders";
import { useSceneStore } from "../../../../store/sceneStore";
import { drawnBy, drawnButton, lastDrawn } from "../../../../test/drawn";
import { mockedIpc } from "../../../../test/ipc";
import { DrillRow } from "../../parts";
import { details, land, open, overview, planet, resetStores, SYSTEM } from "../../inspectorFixture";
import {
  GENERIC_HEAD,
  STAR,
  WORLD,
  armStarClasses,
  stars,
  landPage,
  answerPage,
  answerUnlisted,
  render,
} from "./bodyPageFixture";

bindStores();

afterEach(() => {
  vi.useRealTimers();
});

beforeEach(() => {
  vi.useFakeTimers();
  vi.clearAllMocks();
  resetStores();
});

describe("a body's name", () => {
  it("names an unnamed body alike in its system's list, on its page and where a moon orbits it", async () => {
    await open("save");
    useGameDataStore.setState({ status: "idle" });
    const unnamed = { name: name(""), name_key: "", class: "pc_tropical" };
    await land(
      details({
        planets: [
          planet(WORLD, "", unnamed),
          planet(745, "Nekkar_a", { class: "pc_barren_cold", moon: true }),
        ],
      }),
    );
    await landPage(planetPage({ id: WORLD, ...unnamed }));
    await landPage(planetPage({ id: 745, class: "pc_barren_cold", parent: WORLD }));

    expect(overview()).toContain("Tropical World");
    expect(render(WORLD)).toContain('<span class="name">Tropical World</span>');
    expect(render(745)).toMatch(/Orbits<\/span>.*?Tropical World/);
  });
});

describe("a save body's flags", () => {
  it("come in an editable block before About, which no longer counts them", async () => {
    await open("save");
    await land(
      details({ planets: [planet(WORLD, "Kel", { flags: dayOneFlags("starting_deposit") })] }),
    );
    await landPage(planetPage({ id: WORLD, flags: 1 }));

    const html = render(WORLD);
    expect(html).toContain('aria-label="Flags · 1"');
    expect(html).toContain('<span class="flag-name mono">starting_<wbr/>deposit</span>');
    expect(html.indexOf('aria-label="Flags · 1"')).toBeLessThan(html.indexOf("About"));
    expect(html).not.toContain("1 flag<");
  });
});

describe("a planet with no page of its own", () => {
  it("is the scenario's body page on a scenario, with nothing of the save's to edit", async () => {
    armStarClasses();
    await open("scenario");
    await land(stars());
    await armStar();

    const html = render(STAR);
    expect(html).toContain('<span class="name">Alpha</span>');
    expect(html).not.toContain(GENERIC_HEAD);
    expect(html).not.toContain("Star type");
    expect(html).not.toContain("Deposits");
  });

  function armStar(): Promise<void> {
    return landPage(
      planetPage({
        id: STAR,
        class: "pc_a_star",
        deposits: [{ id: 1, kind: "d_energy_2", swap_type: null }],
      }),
    );
  }

  it("is the generic view when the save cannot answer for the planet", async () => {
    await open("save");
    vi.mocked(ipc.getPlanetPage).mockRejectedValueOnce(new Error("planet #100 not found"));
    usePageStore.getState().request("planet", WORLD);
    await vi.advanceTimersByTimeAsync(0);
    expect(heldPage(usePageStore.getState().held, "planet", WORLD)?.at.kind).toBe("refused");

    const html = render(WORLD);
    expect(html).not.toContain("Deposits");
    expect(html).toContain(GENERIC_HEAD);
  });
});

/**
 * What a save's page edits, a scenario's page shows read from the initializer. Each case runs once
 * per kind on the same world: Nekkar I, an arctic world with a ring, two mineral fields and a moon.
 */
const KINDS: readonly { kind: DocumentKind; edits: boolean }[] = [
  { kind: "save", edits: true },
  { kind: "scenario", edits: false },
];

describe.each(KINDS)("a $kind body's shared fields", ({ kind, edits }) => {
  const MOON = 745;
  const fixed = (n: number) => ({ min: n, max: n });

  async function arm(): Promise<void> {
    await open(kind);
    useGameDataStore.setState({
      names: new Map([
        ["pc_arctic", "Arctic World"],
        ["pc_barren_cold", "Barren World"],
      ]),
    });
    const world = planet(WORLD, "Nekkar_I", {
      class: "pc_arctic",
      size: 16,
      ring: true,
      deposit_keys: [{ key: "d_mineral_fields", count: 2 }],
      layout: bodyLayout({
        orbit: fixed(60),
        at: kind === "save" ? [60, 0] : null,
        size: fixed(16),
      }),
    });
    const moon = planet(MOON, "Nekkar_I_a", {
      class: "pc_barren_cold",
      moon: true,
      parent: WORLD,
      size: 8,
    });
    await land(details({ planets: [world, moon] }));
    if (kind === "save") {
      await answerPage(
        planetPage({
          id: WORLD,
          name: name("Nekkar_I"),
          name_key: "Nekkar_I",
          class: "pc_arctic",
          deposits: [
            { id: 1, kind: "d_mineral_fields", swap_type: null },
            { id: 2, kind: "d_mineral_fields", swap_type: null },
          ],
        }),
      );
    }
  }

  it("heads the page, and shows the class, size, ring, orbit, deposits and moons", async () => {
    await arm();
    const html = drawnBy(() => render(WORLD));

    expect(html, "name").toContain('<span class="name">Nekkar I</span>');
    expect(html.includes(`#${WORLD}`), "entity id").toBe(edits);

    expect(html.includes('<span class="edit-label">Class</span>'), "class field").toBe(edits);
    expect(
      html.includes('<span class="k">Class</span><span>Arctic World</span>'),
      "class row",
    ).toBe(!edits);

    expect(
      /<input type="number"[^>]*aria-label="Size"[^>]*value="16"/.test(html),
      "size field",
    ).toBe(edits);
    expect(
      /<span class="k">Size<\/span><span><span class="sz">.*16<\/span>/.test(html),
      "size row",
    ).toBe(!edits);

    expect(html.includes('<input type="checkbox" checked=""/>Ring</label>'), "ring box").toBe(
      edits,
    );
    expect(html.includes('<span class="k">Ring</span><span>Yes</span>'), "ring row").toBe(!edits);

    expect(
      /<input type="number"[^>]*aria-label="Orbit radius"[^>]*value="60"/.test(html),
      "orbit field",
    ).toBe(edits);
    expect(html.includes('<span class="k">Orbit radius</span><span>60</span>'), "orbit row").toBe(
      !edits,
    );
    expect(html, "system link").toContain('title="Open the system&#x27;s page"');

    expect(html, "deposit count").toContain("Deposits · 2");
    expect(html, "deposit type").toContain('<span class="l1 mono">d_mineral_fields</span>');
    expect(html, "deposit multiple").toContain("×2");
    expect(html.includes('aria-label="Remove d_mineral_fields"'), "deposit remove").toBe(edits);
    expect(html.includes("+ Add deposit or blocker…"), "Add deposit").toBe(edits);

    expect(html, "moon count").toContain("Moons · 1");
    expect(html, "moon name").toContain("Nekkar I a");
    (lastDrawn((el) => el.type === DrillRow, "the moon's row") as { onOpen(): void }).onOpen();
    const { stack } = useInspectorStore.getState();
    expect(stack[stack.length - 1].ref, "moon page").toEqual({
      kind: "body",
      system: SYSTEM,
      id: MOON,
    });
  });
});

describe("a save body its system's details can't list", () => {
  const NEKKAR = planetPage({
    id: WORLD,
    name: name("Nekkar_I"),
    name_key: "Nekkar_I",
    class: "pc_arctic",
    parent: STAR,
    deposits: [{ id: 1, kind: "d_mineral_fields", swap_type: null }],
    moons: [
      { id: 745, name: name("Nekkar_I_a"), name_key: "Nekkar_I_a", class: "pc_frozen", size: 6 },
    ],
  });

  /** Nekkar I's page as the save reads it, with its system's details as `arm` leaves them. */
  function expectDrawnFromItsPage(): void {
    const html = render(WORLD);
    expect(html).toContain('<span class="name">Nekkar I</span>');
    expect(html).toMatch(/<input type="text" aria-label="Name"/);
    expect(html).toContain("Deposits · 1");
    expect(html).toContain('aria-label="Remove d_mineral_fields"');
    expect(html).toContain("+ Add modifier…");
    expect(html).toContain("Moons · 1");
    expect(html).toContain("Nekkar I a");
    expect(html).not.toContain("Reading the planet");
    expect(html).not.toMatch(/Ring/);
  }

  it("shows its page from the save's own read when the details fail to read", async () => {
    await open("save");
    mockedIpc.getSystemDetails.mockRejectedValue(new Error("details failed"));
    useDetailsStore.getState().request([SYSTEM]);
    await vi.advanceTimersByTimeAsync(DETAILS_DEBOUNCE_MS);
    expect(useDetailsStore.getState().failed.has(SYSTEM)).toBe(true);
    await answerPage(NEKKAR);
    await answerUnlisted(NEKKAR);

    expectDrawnFromItsPage();
  });

  it("shows its page from the save's own read when the details don't list it", async () => {
    await open("save");
    await land(details({ planets: [planet(STAR, "Alpha", { class: "pc_a_star" })] }));
    await answerPage(NEKKAR);
    await answerUnlisted(NEKKAR);

    expectDrawnFromItsPage();
  });

  it.each([
    ["the read fails", () => mockedIpc.getUnlistedBody.mockRejectedValueOnce(new Error("gone"))],
    ["the save holds no such planet", () => mockedIpc.getUnlistedBody.mockResolvedValueOnce(null)],
  ])("falls back to the generic view where its own read can't list it: %s", async (_, arm) => {
    await open("save");
    await land(details({ planets: [planet(STAR, "Alpha", { class: "pc_a_star" })] }));
    await answerPage(NEKKAR);
    arm();
    usePageStore.getState().request("unlisted", { id: WORLD, system: SYSTEM });
    await vi.advanceTimersByTimeAsync(0);

    expect(render(WORLD)).toContain(GENERIC_HEAD);
  });

  it("heads the page with the save's entity id while it reads", async () => {
    await open("save");
    const html = render(WORLD);
    expect(html).toContain("Reading the planet…");
    expect(html).toContain(`#${WORLD}`);
  });
});

describe("a save moon's ring", () => {
  const MOON = 745;
  const RING_BOX = /<input type="checkbox"[^>]*\/>Ring<\/label>/;

  async function arm(ring: boolean): Promise<void> {
    await open("save");
    await land(
      details({
        planets: [
          planet(WORLD, "Nekkar_I"),
          planet(MOON, "Nekkar_I_a", { moon: true, parent: WORLD, ring }),
        ],
      }),
    );
    await answerPage(planetPage({ id: MOON, parent: WORLD }));
  }

  it("has no Ring checkbox on a moon without one, since the game draws no ring round a moon", async () => {
    await arm(false);
    expect(render(MOON)).not.toMatch(RING_BOX);
  });

  it("keeps the Ring checkbox on a moon with a ring, so it can be taken off", async () => {
    await arm(true);
    expect(render(MOON)).toContain('<input type="checkbox" checked=""/>Ring</label>');
  });
});

describe("Show in system view", () => {
  const SHOW = ">Show in system view</button>";

  async function arm(): Promise<void> {
    await open("save");
    await land(details({ planets: [planet(WORLD, "Tarkin")] }));
    await answerPage(planetPage({ id: WORLD }));
  }

  it("shows on a body's page, and opens the system view with the body selected and centred", async () => {
    await arm();
    expect(drawnBy(() => render(WORLD))).toContain(SHOW);

    drawnButton("Show in system view").onClick();

    const scene = useSceneStore.getState();
    expect(scene.scene).toEqual({ kind: "system", id: SYSTEM });
    expect(scene.bodySelection).toEqual({ system: SYSTEM, ids: [WORLD] });
    expect(scene.bodyFocus?.id).toBe(WORLD);
  });

  it("hides while the system view shows the body selected, and shows again on the galaxy", async () => {
    await arm();
    useSceneStore.getState().goToBody(SYSTEM, WORLD);
    const html = render(WORLD);
    expect(html).toContain('<span class="name">Tarkin</span>');
    expect(html).not.toContain(SHOW);

    useSceneStore.getState().exitScene();
    expect(render(WORLD)).toContain(SHOW);
  });

  it("hides on a body its system's details don't list, which the system view can't select", async () => {
    await open("save");
    await land(details({ planets: [planet(STAR, "Alpha", { class: "pc_a_star" })] }));
    const tarkin = planetPage({ id: WORLD, name: name("Tarkin"), name_key: "Tarkin" });
    await answerPage(tarkin);
    await answerUnlisted(tarkin);

    const html = render(WORLD);
    expect(html).toContain('<span class="name">Tarkin</span>');
    expect(html).not.toContain(SHOW);
  });
});

describe("a save body's orbit radius", () => {
  it("shows beside what it orbits, where no Orbit block edits it", async () => {
    await open("save");
    useFileSessionStore.setState({ capabilities: { ...SAVE_CAPABILITIES, geometry: false } });
    await land(
      details({
        planets: [
          planet(STAR, "Alpha", { class: "pc_a_star" }),
          planet(WORLD, "Nekkar_I", {
            layout: bodyLayout({ orbit: { min: 60, max: 60 }, at: [60, 0] }),
          }),
        ],
      }),
    );
    await answerPage(planetPage({ id: WORLD, parent: STAR }));

    const html = render(WORLD);
    expect(html).toMatch(
      /Orbits<\/span><span><button[^>]*>Alpha ›<\/button><span class="muted"> radius 60<\/span>/,
    );
    expect(html).not.toContain('<span class="k">Orbit radius</span>');
  });
});
