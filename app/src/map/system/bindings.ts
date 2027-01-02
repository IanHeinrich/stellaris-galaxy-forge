import { useInspectorStore, type EntityRef } from "../../store/inspectorStore";
import { useMapChromeStore } from "../../store/mapChromeStore";
import { usePlanetMoveStore } from "../../store/bodies/planetMoveStore";
import { useMapPlacementStore } from "../../store/pickers/mapPlacementStore";
import { useSceneStore } from "../../store/sceneStore";
import { bindAll, follows, type Binding } from "../follows";
import { SOURCE_FOLLOWS } from "./sources";

/** What a store change moves in the system scene. */
export interface SceneView {
  /** Re-reads the stores and rebuilds the layers, unless nothing they draw moved. */
  refresh(): void;
  /** Rings the body or wormhole the page on top of the inspector's stack opens, where it is the system's. */
  selectBody(top: EntityRef): void;
  /** Brightens what marks the body a panel's link names while the pointer is on the link. */
  linkBody(id: number | null): void;
  /** Marks the planets and fleets selected, those cut, and where a lone cut planet would be pasted. */
  showMove(): void;
  /** Something starts to wait for a click that says where it goes, or no longer does. */
  placingChanged(): void;
  /** Centres the camera on body `id` once the system's layout places it. */
  focusBody(id: number): void;
}

const showMove = (_state: unknown, view: SceneView) => view.showMove();

/** The store fields the system scene follows, and the ones applied as it binds besides. */
const BINDINGS: Array<Binding<SceneView, "bind">> = [
  ...SOURCE_FOLLOWS,
  follows(useSceneStore, [(s) => s.bodyFocus], (s, view) => {
    if (s.bodyFocus) view.focusBody(s.bodyFocus.id);
  }),
  follows(useSceneStore, [(s) => s.linkedBody], (s, view) => view.linkBody(s.linkedBody), "bind"),
  follows(
    useInspectorStore,
    [(s) => s.stack],
    (s, view) => view.selectBody(s.stack[s.stack.length - 1].ref),
    "bind",
  ),
  follows(useSceneStore, [(s) => s.bodySelection, (s) => s.fleetSelection], showMove, "bind"),
  follows(usePlanetMoveStore, [(s) => s.cut], showMove, "bind"),
  follows(useMapChromeStore, [(s) => s.contextMenu], showMove),
  follows(useMapPlacementStore, [(s) => s.waiting], (_s, view) => view.placingChanged()),
];

/** Subscribes the scene to every field it follows and applies the ones that stand now. */
export function bindSystemScene(view: SceneView): () => void {
  return bindAll(BINDINGS, view, (when) => when === "bind");
}
