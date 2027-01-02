import { documentCapabilities, supports } from "../../lib/capabilities";
import { shownBodyName } from "../../lib/details/labels";
import type { GeometryIntent } from "../../lib/details/orbitIntent";
import type { Pt } from "../../lib/geometry/pt";
import { t } from "../../lib/i18n";
import { isEditableTarget, modalDialogOpen } from "../../lib/keys";
import { orbitText, placementAt } from "../../lib/planetMove";
import { bodyEntry, useInspectorStore, wormholeEntry } from "../../store/inspectorStore";
import { useFileSessionStore } from "../../store/fileSessionStore";
import { useMapChromeStore } from "../../store/mapChromeStore";
import { noteScenePointer, planetsCanMove } from "../../store/bodies/planetMoveStore";
import { useMapPlacementStore } from "../../store/pickers/mapPlacementStore";
import { canEnterSystem, useSceneStore } from "../../store/sceneStore";
import type { Camera } from "../Camera";
import type { InputKind } from "../interaction/MapIntent";
import { PointerBridge } from "../interaction/pointerBridge";
import type { Tip } from "../layers/details/Hover";
import { OwnedTooltip } from "../ownedTooltip";
import type { DragStep, HandleRef } from "./drag";
import type { SystemContext } from "./context";
import { handleOwnerAt, pickTarget, sameTarget, type SceneTarget } from "./picking";
import type { PlaceMark } from "./layers/SystemLayer";
import { STRUCTURE_KINDS } from "./structures/kinds";
import { structureIn, type StructureKind } from "./structures/structure";
import { SystemGestureModel, type SystemInput, type SystemIntent } from "./SystemGestureModel";
import { selectedFleets } from "./structures/fleet";
import { movable, tipFor } from "./targets";

const CTRL_KEYS: ReadonlySet<string> = new Set(["Control", "Meta"]);

/** Whether the open document has a page for structure `id` of `kind`, as `ctx` shows it. */
function hasPage(ctx: SystemContext, kind: StructureKind, id: number): boolean {
  const needs = STRUCTURE_KINDS[kind].pageNeeds(ctx, id);
  if (needs === null) return false;
  return supports(documentCapabilities(useFileSessionStore.getState()), needs);
}

/** Whether something picked waits for a click to say where it goes. */
const placing = () => useMapPlacementStore.getState().waiting !== null;

/** What the scene's pointer controller reads from the scene and asks of it. */
export interface InteractionScene {
  /** What the scene shows, a preview included. */
  context(): SystemContext;
  /** What the scene shows without a preview, which a drag starts from. */
  frame(): SystemContext;
  /** The body or structure whose shown name plate covers the screen point, or null. */
  plateAt(sx: number, sy: number): SceneTarget | null;
  /** The tooltip of the mark or resource icon under the screen point on `target`'s plate, or null. */
  markTipAt(target: SceneTarget, sx: number, sy: number): Tip | null;
  hover(target: SceneTarget | null): void;
  /** Shows the handles of one band, the one the pointer is over or the one dragged, or none. */
  revealHandles(owner: HandleRef | null): void;
  selectLane(neighbour: number | null): void;
  /** Shows where a drag would put things, or drops what was shown. */
  preview(step: DragStep | null): void;
  /** Sends the drag's intent, and keeps its preview until the edit lands. */
  commit(intent: GeometryIntent): void;
  /** Marks where a click would put what waits for one, or takes the mark down. */
  aim(mark: PlaceMark | null, belt?: GeometryIntent): void;
  /** Keeps what is shown until the edit `sent` lands, or drops it once refused. */
  hold(sent: Promise<boolean>): void;
  /** Whether a released drag's preview is still up, waiting for its edit to land. */
  holding(): boolean;
}

/**
 * Turns the canvas's pointer events into `SystemInput` for the scene's gesture model, while the
 * scene is shown, and carries out what the model asks against the scene and the stores.
 */
export class SystemInteraction {
  private readonly model = new SystemGestureModel();
  private readonly intent: SystemIntent;
  private readonly tip = new OwnedTooltip();
  /** What a drag reads out at the pointer. */
  private readonly readout = new OwnedTooltip();
  private readonly pointer: PointerBridge<SystemInput>;
  /** The last hover and its tooltip, kept while the pointer stays on it and the context stands. */
  private hovered: {
    target: SceneTarget | null;
    ctx: SystemContext | null;
    tip: Tip | null;
    sx: number;
    sy: number;
  } = { target: null, ctx: null, tip: null, sx: 0, sy: 0 };
  private readonly at: Pt = { x: 0, y: 0 };
  /**
   * The last move the pointer made, which a change of Shift or Ctrl, or a regroup of the fleets,
   * feeds to the model again; null once the pointer has left or opened a menu.
   */
  private lastMove: SystemInput | null = null;
  /** Why the last drag was refused, said in the status bar until the pointer rests elsewhere. */
  private refusal: string | null = null;
  private readonly keyListeners: Array<() => void> = [];
  /** Whether the last press held Shift or Ctrl, which makes a click on a body or fleet toggle it. */
  private pressToggles = false;
  /** Whether the scene marks where a click would put what waits for one. */
  private aiming = false;

  constructor(
    private readonly canvas: HTMLCanvasElement,
    private readonly cam: Camera,
    private readonly scene: InteractionScene,
  ) {
    this.intent = {
      hover: (target, sx, sy) => {
        if (placing()) this.aim(sx, sy);
        else this.hover(target, sx, sy);
      },
      selectLane: (neighbour) => this.scene.selectLane(neighbour),
      enterSystem: (id) => {
        if (canEnterSystem()) useSceneStore.getState().enterSystem(id);
      },
      contextMenu: (target, x, y) => {
        this.lastMove = null;
        this.stopAiming();
        this.hover(null, x, y);
        if (target.kind === "body" && !this.selected(target.id)) {
          this.selectAlone(target.system, target.id);
        }
        useMapChromeStore.getState().openContextMenu({ target, x, y });
      },
      openBody: (system, id) => this.openBody(system, id),
      openWormhole: (system, id) => this.openWormhole(system, id),
      openStructure: (system, kind, id) => this.openStructure(system, kind, id),
      showSystem: () => {
        useSceneStore.getState().clearPicked();
        useSceneStore.getState().spreadOut([]);
        useInspectorStore.getState().popTo(0);
      },
      place: (wx, wy) => this.scene.hold(useMapPlacementStore.getState().placeAt(wx, wy)),
      frame: () => this.scene.frame(),
      preview: (step) => this.preview(step),
      commit: (intent) => {
        this.readout.hide();
        this.scene.commit(intent);
      },
      refuse: (reason) => this.refuse(reason),
    };
    this.pointer = new PointerBridge(
      canvas,
      cam,
      (kind, e) => this.input(kind, e),
      {
        handle: (input) => this.model.handle(input, this.intent),
        cursor: () => this.model.cursor() || (placing() ? "crosshair" : ""),
        busy: () => this.model.busy(),
      },
      {
        moved: (_input, panned) => {
          if (panned && !this.model.dragging()) this.rest();
        },
        left: () => {
          noteScenePointer(null);
          if (this.model.busy()) return;
          this.lastMove = null;
          this.rest();
        },
        rest: () => this.rest(),
        remeasure: (input) => this.remeasure(input),
      },
    );
  }

  activate(): void {
    this.pointer.bind();
    this.bindKeys();
  }

  deactivate(): void {
    for (const off of this.keyListeners.splice(0)) off();
    this.pointer.unbind();
    this.model.cancel(this.intent);
    this.model.reset();
    this.lastMove = null;
    this.rest();
    this.canvas.style.cursor = "";
  }

  /** Takes down what follows the pointer: the hover, its tooltip and the handles near it. */
  private rest(): void {
    this.stopAiming();
    this.hover(null, 0, 0);
    this.scene.revealHandles(null);
  }

  /** Something starts to wait for a click, or no longer does: the pointer shows which. */
  placingChanged(): void {
    if (placing()) this.hoverAgain();
    else this.stopAiming();
    this.pointer.showCursor();
  }

  /** Marks where a click at the screen point would put what waits for one, and reads it out there. */
  private aim(sx: number, sy: number): void {
    const { waiting } = useMapPlacementStore.getState();
    if (waiting === null || this.scene.holding()) return;
    this.hover(null, sx, sy);
    const { x, y } = this.cam.screenToWorld(sx, sy, this.at);
    const at = placementAt(x, y);
    const { system, belt } = waiting;
    this.aiming = true;
    if (belt === null) {
      this.scene.aim({ kind: "point", x, y });
    } else {
      const radius = Math.max(1, at.radius);
      this.scene.aim({ kind: "belt", radius }, { kind: "addBelt", system, beltKind: belt, radius });
    }
    const title =
      belt === null ? orbitText(at) : t("map.system.belt_radius", { radius: String(at.radius) });
    this.readout.show({ title, lines: [], x: sx, y: sy });
  }

  private stopAiming(): void {
    if (!this.aiming) return;
    this.aiming = false;
    this.readout.hide();
    this.scene.aim(null);
  }

  /** Keeps a drag under the pointer when the camera moved without it. */
  follow(): void {
    this.pointer.follow();
  }

  /** The pan keys are held, or not: the map pans under a resting pointer as the middle button pans it. */
  panKeys(held: boolean): void {
    if (this.pointer.holdKeys(held) && !held) this.hoverAgain();
  }

  /** Drops a drag in progress, as Esc does. */
  cancelDrag(): void {
    if (this.model.dragging()) this.dropGesture();
  }

  /** Drops whatever gesture is going, a pan too, with the pointer still over the canvas. */
  private dropGesture(): void {
    this.pointer.drop();
    this.model.cancel(this.intent);
    this.pointer.showCursor();
  }

  /** Forgets the arrow the pointer rests on, whose neighbour an edit has renumbered. */
  dropExit(): void {
    if (this.hovered.target?.kind === "exit") this.hover(null, 0, 0);
  }

  /** Builds the tooltip shown again from the scene's new context, where the pointer rests. */
  contextChanged(): void {
    const { target, sx, sy } = this.hovered;
    if (target !== null) this.hover(target, sx, sy);
  }

  /** Hovers what is under the pointer now, after a regroup put something else there. */
  regrouped(): void {
    this.hoverAgain();
  }

  private hoverAgain(): void {
    const last = this.lastMove;
    if (last === null || this.model.busy()) return;
    this.pointer.move({ ...this.remeasure(last), ...this.pick(last.sx, last.sy) });
  }

  /** Esc drops a gesture and goes no further; Shift or Ctrl going down or up moves a drag again. */
  private bindKeys(): void {
    const down = (e: KeyboardEvent) => {
      this.modifierChanged(e.key, true);
      if (e.key !== "Escape" || isEditableTarget(e.target) || modalDialogOpen()) return;
      if (!this.model.busy() && !this.pointer.panning) return;
      e.stopImmediatePropagation();
      this.dropGesture();
    };
    const up = (e: KeyboardEvent) => {
      this.modifierChanged(e.key, false);
    };
    // The pointer's release may never reach a window that lost focus mid-drag.
    const blur = () => this.dropGesture();
    window.addEventListener("keydown", down, { capture: true });
    window.addEventListener("keyup", up, { capture: true });
    window.addEventListener("blur", blur);
    this.keyListeners.push(() => {
      window.removeEventListener("keydown", down, { capture: true });
      window.removeEventListener("keyup", up, { capture: true });
      window.removeEventListener("blur", blur);
    });
  }

  /** Shift or Ctrl went down or up with the pointer still: a drag sees its last move again under it. */
  private modifierChanged(key: string, held: boolean): void {
    const last = this.lastMove;
    if (!last || !this.model.dragging()) return;
    const shift = key === "Shift" ? held : last.shift;
    const ctrl = CTRL_KEYS.has(key) ? held : last.ctrl;
    if (shift === last.shift && ctrl === last.ctrl) return;
    this.pointer.handle(this.remeasure({ ...last, shift, ctrl }));
  }

  /**
   * `input` at the same screen point under the camera as it stands now, kept as the last move. It
   * keeps its target, since a drag in progress owns it.
   */
  private remeasure(input: SystemInput): SystemInput {
    const w = this.cam.screenToWorld(input.sx, input.sy, this.at);
    this.lastMove = { ...input, wx: w.x, wy: w.y, scale: this.cam.scale };
    return this.lastMove;
  }

  private preview(step: DragStep | null): void {
    this.scene.preview(step);
    const last = this.lastMove;
    if (!step || !last) {
      this.readout.hide();
      return;
    }
    const { text, tone } = step.readout;
    this.readout.show({ title: text, lines: [], x: last.sx, y: last.sy, ...(tone && { tone }) });
  }

  private refuse(reason: string): void {
    this.refusal = reason;
    useMapChromeStore.getState().setSceneHint(reason);
  }

  /** Takes the last refusal out of the status bar, if it is still what the bar says. */
  private dropRefusal(): void {
    if (this.refusal === null) return;
    const chrome = useMapChromeStore.getState();
    if (chrome.sceneHint === this.refusal) chrome.setSceneHint(null);
    this.refusal = null;
  }

  /** A click on a body selects it and opens its page; with Shift or Ctrl it toggles it instead. */
  private openBody(system: number, id: number): void {
    if (!this.scene.context().bodyById.get(id)?.planet) return;
    // A drag opens its body's page as it starts, while the model is still busy with the press.
    if (this.pressToggles && !this.model.busy() && planetsCanMove()) {
      useSceneStore.getState().toggleBody(system, id);
    } else {
      this.selectAlone(system, id);
    }
  }

  /** A click on a wormhole selects it alone and opens its page. */
  private openWormhole(system: number, id: number): void {
    const hole = this.scene.context().wormholes.find((w) => w.id === id);
    if (!hole) return;
    useSceneStore.getState().clearPicked();
    useInspectorStore.getState().openFromMap(wormholeEntry(system, id, hole.plateName));
  }

  /**
   * A click on a megastructure, starbase or fleet selects it alone and opens its page, where it
   * has one. A click on a count of fleets opens the system's page at the list they are in. With
   * Shift or Ctrl it toggles the fleet, or all a count stands for, instead.
   */
  private openStructure(system: number, kind: StructureKind, id: number): void {
    const ctx = this.scene.context();
    const shown = structureIn(ctx, kind, id);
    if (!shown) return;
    if (kind === "fleet" || kind === "fleet_group") {
      // A drag of one selected fleet takes them all along.
      if (this.model.busy() && selectedFleets(system, id).length > 1) return;
      if (this.pressToggles && !this.model.busy() && hasPage(ctx, kind, id)) {
        useSceneStore.getState().toggleFleets(system, shown.members ?? [id]);
        return;
      }
    }
    useSceneStore.getState().clearPicked();
    if (!hasPage(ctx, kind, id)) return;
    STRUCTURE_KINDS[kind].open(ctx, system, id, shown.name);
  }

  private selectAlone(system: number, id: number): void {
    useSceneStore.getState().selectBody(system, id);
    this.showBody(system, id);
  }

  private showBody(system: number, id: number): void {
    const ctx = this.scene.context();
    const planet = ctx.bodyById.get(id)?.planet;
    if (!planet) return;
    const name = shownBodyName(planet, ctx.givenNames, ctx.names);
    useInspectorStore.getState().openFromMap(bodyEntry(system, id, name));
  }

  private selected(id: number): boolean {
    return useSceneStore.getState().bodySelection?.ids.includes(id) === true;
  }

  private hover(target: SceneTarget | null, sx: number, sy: number): void {
    const last = this.hovered;
    const ctx = this.scene.context();
    const moved = !sameTarget(target, last.target);
    if (moved) {
      this.scene.hover(target);
      this.dropRefusal();
    }
    const own = moved || ctx !== last.ctx ? tipFor(ctx, target) : last.tip;
    this.hovered = { target, ctx, tip: own, sx, sy };
    const tip = (target === null ? null : this.scene.markTipAt(target, sx, sy)) ?? own;
    if (tip) this.tip.show({ ...tip, x: sx, y: sy });
    else this.tip.hide();
  }

  /** What the screen point (sx, sy) is over, with the handles of the band there shown. */
  private pick(sx: number, sy: number): Pick<SystemInput, "system" | "target" | "draggable"> {
    const ctx = this.scene.context();
    const w = this.cam.screenToWorld(sx, sy, this.at);
    const shown = ctx.drag?.handle ?? handleOwnerAt(ctx, this.cam, w);
    this.scene.revealHandles(shown);
    const target = pickTarget(ctx, this.cam, w, () => this.scene.plateAt(sx, sy), shown);
    return {
      system: ctx.id,
      target,
      draggable: !placing() && !this.scene.holding() && movable(ctx, target),
    };
  }

  private input(kind: InputKind, e: PointerEvent): SystemInput {
    const picked = this.pick(e.offsetX, e.offsetY);
    const { system } = picked;
    const w = this.cam.screenToWorld(e.offsetX, e.offsetY, this.at);
    const input: SystemInput = {
      kind,
      sx: e.offsetX,
      sy: e.offsetY,
      wx: w.x,
      wy: w.y,
      button: e.button,
      shift: e.shiftKey === true,
      ctrl: e.ctrlKey === true || e.metaKey === true,
      scale: this.cam.scale,
      time: e.timeStamp,
      placing: placing(),
      ...picked,
    };
    if (kind === "down") this.pressToggles = input.shift || input.ctrl;
    if (kind === "move") {
      this.lastMove = input;
      noteScenePointer(system === null ? null : { system, x: w.x, y: w.y });
    }
    return input;
  }
}
