/** The canvas, galaxy and hooks an interaction controller test runs over. */
import { afterEach, beforeEach, vi } from "vitest";
import "pixi.js/events";
import { Container, Texture, type Graphics, type Renderer } from "pixi.js";
import type { Nebula } from "../../generated/Nebula";
import type { SystemDetails } from "../../generated/SystemDetails";
import type { SystemNode } from "../../generated/SystemNode";
import type { CommandEffects } from "../../store/commands";
import { useDetailsStore } from "../../store/detailsStore";
import { useEditorStore } from "../../store/editorStore";
import { OPEN_RESULT } from "../../store/fixture";
import { useGalaxyStore } from "../../store/galaxyStore";
import { useMapChromeStore } from "../../store/mapChromeStore";
import { useToolStore } from "../../store/toolStore";
import {
  fleetSummary,
  lanesTo,
  megastructureSummary,
  systemDetails,
  systemNode,
} from "../../test/builders";
import { recordingCanvas, stubWindowKeys } from "../../test/canvas";
import { Camera } from "../Camera";
import { DrawnPositions } from "../drawnPositions";
import { HighlightsLayer } from "../layers/HighlightsLayer";
import type { MapLayer } from "../layers/MapLayer";
import { EARTH, SUN } from "../system/fixture";
import { SystemScene } from "../system/SystemScene";
import { InteractionController } from "./InteractionController";

/** What a test drives of whichever view it shows: the galaxy's controller, or the system scene. */
interface Controller {
  /** Keeps what is held under the pointer after the camera moved. */
  follow(): void;
  panKeys(held: boolean): void;
  activate(): void;
  deactivate(): void;
  dispose(): void;
}

let controller: Controller | null = null;
let keys: ReturnType<typeof stubWindowKeys>;

/** The controller the last `mapOver` or `systemOver` built. */
export function current(): Controller {
  if (!controller) throw new Error("no controller: call mapOver or systemOver first");
  return controller;
}

/** Sends a key event to the window the controller listens on. */
export const key: ReturnType<typeof stubWindowKeys> = (type, name) => keys(type, name);

/** Fresh stores, frames that run at once and window keys before each test; the controller disposed after. */
export function installControllerHooks(): void {
  beforeEach(() => {
    keys = stubWindowKeys();
    // A frame runs at once, and hands back no handle, so every move draws straight away.
    vi.stubGlobal("requestAnimationFrame", (draw: FrameRequestCallback) => {
      draw(0);
      return 0;
    });
    vi.stubGlobal("cancelAnimationFrame", () => undefined);
    useEditorStore.setState({ ...useEditorStore.getInitialState() });
    useToolStore.setState({ ...useToolStore.getInitialState() });
    useMapChromeStore.setState({ ...useMapChromeStore.getInitialState() });
  });

  afterEach(() => {
    controller?.dispose();
    controller = null;
    useDetailsStore.getState().clear();
    vi.unstubAllGlobals();
  });
}

export /** A galaxy of `systems` and `nebulae` on an 800 by 600 canvas, and a controller over it. */
function mapOver(systems: SystemNode[], layers: MapLayer[] = [], nebulae: Nebula[] = []) {
  useGalaxyStore.getState().load({ ...OPEN_RESULT.galaxy, systems, nebulae });
  const cam = new Camera();
  cam.setViewport(800, 600);
  const surface = recordingCanvas();
  const positions = new DrawnPositions(cam);
  const highlights = new HighlightsLayer(positions);
  const root = new Container();
  for (const layer of layers) root.addChild(layer.container);
  controller = new InteractionController(surface, cam, highlights, layers, positions, root);
  return { cam, surface, highlights, positions, root };
}

/** A system with something of each kind that can be dragged, none near another. */
export function draggableSystem(): SystemDetails {
  return systemDetails({
    id: 5,
    inner_radius: 400,
    planets: [SUN, EARTH],
    belts: [{ kind: "rocky_asteroid_belt", inner_radius: 120 }],
    wormholes: [{ id: 30, bypass: 31, kind: "wormhole", partner: 8, x: 0, y: 200 }],
    megastructures: [megastructureSummary({ id: 40, kind: "gateway_final", at: [0, -200] })],
    fleets_present: [fleetSummary({ id: 20, at: [-200, 0] })],
  });
}

/** The system scene over `details`, sized as `mapOver`'s canvas, after its first frame. */
export function systemOver(details: SystemDetails) {
  const { id } = details;
  useGalaxyStore.getState().load({ ...OPEN_RESULT.galaxy, systems: [systemNode({ id })] });
  useDetailsStore.setState({ details: new Map([[id, details]]) });
  const renderer = { generateTexture: () => new Texture() } as unknown as Renderer;
  const surface = recordingCanvas();
  const scene = new SystemScene(renderer, surface);
  controller = {
    follow: () => scene.tick(),
    panKeys: (held) => scene.panKeys(held),
    activate: () => scene.activate(),
    deactivate: () => scene.deactivate(),
    dispose: () => scene.dispose(),
  };
  scene.show(id, 1);
  scene.cam.setViewport(800, 600);
  scene.activate();
  scene.tick();
  return { cam: scene.cam, surface, scene };
}

export /** Two systems 100 apart across the origin with a lane between, and a controller over them. */
function laned(tool: "select" | "cut") {
  useToolStore.setState({ tool, size: 40, symmetry: { kind: "off" } });
  const { cam, surface, highlights } = mapOver([
    systemNode({ id: 1, x: -50, lanes: lanesTo(2) }),
    systemNode({ id: 2, x: 50, lanes: lanesTo(1) }),
  ]);
  const brush = (label: string) => highlights.brush.container.getChildByLabel(label) as Graphics;
  const mid = cam.worldToScreen(0, 0);
  const star = cam.worldToScreen(-50, 0);
  return { surface, highlights, brush, mid, star };
}

/** An edit that settles only when the test says so. */
export function pending() {
  let settle: (applied: boolean) => void = () => undefined;
  const promise = new Promise<boolean>((resolve) => (settle = resolve));
  return { promise, settle };
}

export const effects: CommandEffects = {
  focusSearch: () => undefined,
  browseInitializers: () => undefined,
};
