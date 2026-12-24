import { DrawnPositions } from "../drawnPositions";
import { afterEach, describe, expect, it, vi } from "vitest";
import { until } from "../../test/wait";

vi.mock("../../api/gamedata", () => import("../../test/textures"));

import { BitmapText, type Container } from "pixi.js";
import type { SystemDetails } from "../../generated/SystemDetails";
import { DETAILS_MIN_SCALE } from "../../lib/details/layout";
import type { BypassKinds } from "../../lib/details/icons";
import { showText, t } from "../../lib/i18n";
import { ENGLISH_TAG } from "../../lib/i18n/catalogue";
import { PSEUDO } from "../../lib/i18n/pseudo";
import { clearTextures } from "../../lib/visual/textures";
import { useMapChromeStore } from "../../store/mapChromeStore";
import { megastructureSummary, planetSummary, systemDetails } from "../../test/builders";
import { getTextures, resetTextureFetch, textureFetch } from "../../test/textures";
import { DetailsLayer } from "./DetailsLayer";
import { mapContext, stubTextMeasurement, mapNode, viewport } from "./fixture";

stubTextMeasurement();

const SOL = mapNode(0, 0, "Sol");
const ALPHA = mapNode(1, 20, "Alpha");
/** Far enough out that it is only in view once the camera has panned to it. */
const DISTANT = mapNode(2, 400, "Distant");
const NODES = [SOL, ALPHA, DISTANT];
const IN_VIEW = 2;

const CLOSE = DETAILS_MIN_SCALE;

const DETAILS = new Map(NODES.map((s) => [s.id, systemDetails({ id: s.id })]));

/** Every text a row draws under `c`. */
function texts(c: Container): BitmapText[] {
  return [...(c instanceof BitmapText && c.visible ? [c] : []), ...c.children.flatMap(texts)];
}

afterEach(() => {
  showText(ENGLISH_TAG, null);
  resetTextureFetch();
  clearTextures();
  vi.restoreAllMocks();
});

describe("the details layer's rows", () => {
  it("lays a row out again for a zoom, a details change or a row coming into view, never a pan", () => {
    let laidOut = 0;
    const ctx = mapContext(NODES, {
      details: DETAILS,
      detailsVersion: 1,
      nodeName: (name) => {
        laidOut++;
        return name.key;
      },
    });
    const layer = new DetailsLayer(new DrawnPositions());
    layer.rebuild(ctx);
    viewport(layer, CLOSE);
    expect(laidOut).toBe(IN_VIEW);

    laidOut = 0;
    viewport(layer, CLOSE, { x: 5, y: 0 });
    expect(laidOut).toBe(0);

    viewport(layer, CLOSE + 1, { x: 5, y: 0 });
    expect(laidOut).toBe(IN_VIEW);

    laidOut = 0;
    layer.rebuild({ ...ctx, detailsVersion: 2 });
    viewport(layer, CLOSE + 1, { x: 5, y: 0 });
    expect(laidOut).toBe(IN_VIEW);

    laidOut = 0;
    viewport(layer, CLOSE + 1, { x: DISTANT.x, y: 0 });
    expect(laidOut).toBe(1);
  });

  it("lays a row out again for a delta that renamed its system, at the same zoom", () => {
    let laidOut = 0;
    const ctx = mapContext(NODES, {
      details: DETAILS,
      detailsVersion: 1,
      nodeName: (name) => {
        laidOut++;
        return name.key;
      },
    });
    const layer = new DetailsLayer(new DrawnPositions());
    layer.rebuild(ctx);
    viewport(layer, CLOSE);

    laidOut = 0;
    const renamed = { ...SOL, name: { key: "Helios", literal: true, variables: [] } };
    layer.applyDelta({ systems: [renamed] });
    viewport(layer, CLOSE);

    expect(laidOut).toBe(IN_VIEW);
  });

  it("draws a system's megastructure, dig site and pre-FTL icons right of its name, and never an anomaly", async () => {
    vi.spyOn(console, "warn").mockImplementation(() => {});
    textureFetch.mode = "views";
    textureFetch.fails = () => true;
    const natives = planetSummary({
      id: 7,
      colonised: true,
      owner: 10,
      pre_ftl: true,
      anomaly: "AIANOM_RESEARCHDEPO_CAT",
    });
    const sol: SystemDetails = {
      ...systemDetails({ id: SOL.id }),
      planets: [natives],
      megastructures: [
        megastructureSummary({ id: 50, kind: "dyson_sphere_2", planet: 7, at: null }),
      ],
      sites: [{ id: 60, kind: "site_tiyanki_graveyard", planet: 7 }],
    };
    const layer = new DetailsLayer(new DrawnPositions());
    layer.rebuild(mapContext(NODES, { details: new Map([[SOL.id, sol]]), detailsVersion: 1 }));
    viewport(layer, CLOSE);
    const glyphs = () =>
      texts(layer.container)
        .filter((t) => t.text !== "Sol")
        .sort((a, b) => a.x - b.x)
        .map((t) => t.text);
    await until(() => {
      viewport(layer, CLOSE);
      expect(glyphs()).toEqual(["◈", "⚱", "☗"]);
    });
    layer.destroy();
  });
});

describe("a row's bypass icon", () => {
  const gated = mapContext([{ ...SOL, bypass_ids: [1] }], {
    details: DETAILS,
    detailsVersion: 1,
    bypasses: [{ type: "gateway", system: SOL.id, active: false }],
  });

  it("reads in the language shown as soon as it changes", async () => {
    vi.spyOn(console, "warn").mockImplementation(() => {});
    textureFetch.mode = "views";
    textureFetch.fails = () => true;
    const layer = new DetailsLayer(new DrawnPositions());
    layer.rebuild(gated);
    viewport(layer, CLOSE);
    const title = () => {
      const glyph = texts(layer.container).find((c) => c.text === "◎");
      glyph?.emit("pointerover", { global: { x: 4, y: 6 } } as never);
      return useMapChromeStore.getState().tooltip?.title;
    };
    const english = t("details.bypass.gateway_inactive");
    await until(() => expect(title()).toBe(english));

    showText(PSEUDO, null);
    expect(t("details.bypass.gateway_inactive")).not.toBe(english);
    await until(() => expect(title()).toBe(t("details.bypass.gateway_inactive")));
    layer.destroy();
  });

  it("wears the install's own frame once the game data lands", async () => {
    textureFetch.mode = "views";
    textureFetch.fails = () => true;
    vi.spyOn(console, "warn").mockImplementation(() => {});
    const kinds: BypassKinds = new Map([
      [
        "gateway",
        { key: "gateway", icon_frame: 91, always_active: false, scripted_connection: false },
      ],
    ]);
    const layer = new DetailsLayer(new DrawnPositions());
    layer.rebuild(gated);
    viewport(layer, CLOSE);
    layer.rebuild({ ...gated, bypassKinds: kinds });
    await until(() =>
      expect(vi.mocked(getTextures).mock.calls.flat(2)).toContain("sprite:GFX_ship_class_small#91"),
    );
    layer.destroy();
  });
});
