import { Container, Graphics } from "pixi.js";
import { afterEach, describe, expect, it } from "vitest";
import type { SpecialSystem } from "../../generated/SpecialSystem";
import { showText, t } from "../../lib/i18n";
import { ENGLISH_TAG } from "../../lib/i18n/catalogue";
import { PSEUDO } from "../../lib/i18n/pseudo";
import { useMapChromeStore } from "../../store/mapChromeStore";
import { megastructureSummary, megastructureTypeView, systemDetails } from "../../test/builders";
import { DrawnPositions } from "../drawnPositions";
import { mapContext, mapNode, stubTextMeasurement, viewport } from "./fixture";
import { SpecialLayer } from "./SpecialLayer";

stubTextMeasurement();

/** A system whose badge has nothing to say but its kind. */
const HOLY: SpecialSystem = {
  id: 0,
  primary: "holy_world",
  kinds: ["holy_world"],
  label: "",
  countries: [],
  label_is_generated_name: false,
  initializer: "",
  initializer_known: true,
  source_file: null,
  flags: [],
};

/** Every text drawn under `container`. */
function textsIn(container: Container): string[] {
  return container.children.flatMap((child) => [
    ...("text" in child && typeof child.text === "string" ? [child.text] : []),
    ...textsIn(child as Container),
  ]);
}

describe("a special system's badge", () => {
  let layer: SpecialLayer | null = null;
  afterEach(() => {
    layer?.destroy();
    layer = null;
    showText(ENGLISH_TAG, null);
  });

  it("reads in the language shown as soon as it changes", () => {
    layer = new SpecialLayer(new DrawnPositions());
    layer.setShownKinds(new Set(["holy_world"]));
    layer.rebuild(mapContext([mapNode(0, 0, "Sol")], { special: new Map([[0, HOLY]]) }));
    viewport(layer, 3);
    const english = t("edits.special.holy_world.label");
    expect(textsIn(layer.container)).toContain(english);

    showText(PSEUDO, null);
    expect(textsIn(layer.container)).toContain(t("edits.special.holy_world.label"));
    expect(textsIn(layer.container)).not.toContain(english);
  });

  it("names a landmark after its first structure, a catapult the game data says is a bypass included", () => {
    const type = megastructureTypeView("quantum_catapult_3", { bypass_type: "quantum_catapult" });
    const landmark: SpecialSystem = { ...HOLY, primary: "landmark", kinds: ["landmark"] };
    layer = new SpecialLayer(new DrawnPositions());
    layer.setShownKinds(new Set(["landmark"]));
    layer.rebuild(
      mapContext([mapNode(0, 0, "Sol")], {
        special: new Map([[0, landmark]]),
        details: new Map([
          [0, systemDetails({ id: 0, megastructures: [megastructureSummary({ kind: type.key })] })],
        ]),
        megastructureTypes: new Map([[type.key, type]]),
        names: new Map([[type.key, "Quantum Catapult"]]),
      }),
    );
    viewport(layer, 3);
    expect(textsIn(layer.container)).toContain("Quantum Catapult");
  });

  it("takes its tooltip down when another galaxy replaces it", () => {
    layer = new SpecialLayer(new DrawnPositions());
    layer.setShownKinds(new Set(["holy_world"]));
    const sol = [mapNode(0, 0, "Sol")];
    layer.rebuild(mapContext(sol, { special: new Map([[0, HOLY]]) }));
    viewport(layer, 3);
    const plate = (layer.container.children[0] as Container).children.find(
      (c): c is Graphics => c instanceof Graphics && c.eventMode === "static",
    );
    plate?.emit("pointerover", { global: { x: 4, y: 6 } } as never);
    expect(useMapChromeStore.getState().tooltip).toMatchObject({
      title: t("edits.special.holy_world.label"),
    });

    const next = mapContext(sol);
    layer.rebuild({ ...next, galaxy: next.galaxy && { ...next.galaxy } });
    expect(useMapChromeStore.getState().tooltip).toBeNull();
  });
});
