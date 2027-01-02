import { useEffect, useRef, type ReactElement } from "react";
import type { Side } from "../../lib/menuAim";
import { useMapChromeStore, type ContextTarget } from "../../store/mapChromeStore";
import { useOutsidePress } from "../useOutsidePress";
import { menuItems, menuKeyDown } from "../menuKeys";
import { usePlacedBeside } from "./usePlacedBeside";
import { BeltMenu } from "./contextMenu/BeltMenu";
import { BodyMenu } from "./contextMenu/BodyMenu";
import { BodyRowMenu } from "./contextMenu/BodyRowMenu";
import { FeZoneMenu } from "./contextMenu/FeZoneMenu";
import { FleetMenu } from "./contextMenu/FleetMenu";
import { LaneMenu } from "./contextMenu/LaneMenu";
import { MegastructureMenu } from "./contextMenu/MegastructureMenu";
import type { Frame } from "./contextMenu/MenuFrame";
import { MenuSide } from "./contextMenu/menuState";
import { NebulaMenu } from "./contextMenu/NebulaMenu";
import { PreventedMenu } from "./contextMenu/PreventedMenu";
import { SceneSpaceMenu } from "./contextMenu/SceneSpaceMenu";
import { SpaceMenu } from "./contextMenu/SpaceMenu";
import { BeltKindMenu, SystemAddMenu } from "./contextMenu/SystemAddMenu";
import { SystemMenu } from "./contextMenu/SystemMenu";
import "./overlays.css";

/** Whether the menu was asked for on a row of an Inspector list rather than on the map. */
function onRow(target: ContextTarget): boolean {
  return target.kind === "bodyRow" || target.kind === "fleetRow";
}

/** Whether a button of the page opened the menu, which then hangs from the button. */
function underButton(target: ContextTarget): boolean {
  return target.kind === "systemAdd" || target.kind === "beltKinds";
}

/**
 * The gesture model's right-click menu (ADR 0003). Its place comes in `.map-area` pixels, and it
 * opens right of the pointer, or left of it on a row, since the rows are in the dock at the
 * window's right edge; `usePlacedBeside` keeps it in the window. A menu a row or a button of the
 * page opened gives the focus back to it as it closes. The map takes no focus, so one opened there gives none.
 */
export function ContextMenu() {
  const contextMenu = useMapChromeStore((s) => s.contextMenu);
  const closeContextMenu = useMapChromeStore((s) => s.closeContextMenu);
  const ref = useRef<HTMLDivElement>(null);
  const prefer: Side = contextMenu !== null && onRow(contextMenu.target) ? "left" : "right";
  const placed = usePlacedBeside(
    contextMenu,
    ref,
    () => {
      const area = ref.current?.parentElement?.getBoundingClientRect();
      if (contextMenu === null || area === undefined) return null;
      const left = area.left + contextMenu.x;
      const top = area.top + contextMenu.y;
      return { rect: { left, top, right: left, bottom: top }, top };
    },
    { prefer },
  );

  useOutsidePress(contextMenu !== null, closeContextMenu, ref);
  useEffect(() => {
    if (contextMenu === null) return undefined;
    const { target } = contextMenu;
    const onPage = onRow(target) || underButton(target);
    const opener = onPage ? (document.activeElement as HTMLElement) : null;
    menuItems(ref.current)[0]?.focus();
    if (opener === null) return undefined;
    // As it closes, and before the item picked runs, so a dialog that opens gives focus back too.
    return useMapChromeStore.subscribe((now, was) => {
      if (was.contextMenu === contextMenu && now.contextMenu === null && opener.isConnected)
        opener.focus({ preventScroll: true });
    });
  }, [contextMenu]);

  const onKeyDown = (e: React.KeyboardEvent) => {
    menuKeyDown(ref.current, e);
  };

  if (!contextMenu) return null;
  // Its own width, or the edge squeezes it narrow before it can be measured.
  const at = placed ?? { left: contextMenu.x, top: contextMenu.y, side: prefer };
  const style = {
    position: placed === null ? undefined : ("fixed" as const),
    left: at.left,
    top: at.top,
    width: "max-content",
  };
  const frame = { ref, onKeyDown, style };
  return <MenuSide value={at.side}>{menuOf(contextMenu.target, frame)}</MenuSide>;
}

function menuOf(target: ContextTarget, frame: Frame): ReactElement {
  switch (target.kind) {
    case "space":
      return <SpaceMenu target={target} frame={frame} />;
    case "system":
      return <SystemMenu target={target} frame={frame} />;
    case "nebula":
      return <NebulaMenu target={target} frame={frame} />;
    case "feZone":
      return <FeZoneMenu target={target} frame={frame} />;
    case "lane":
      return <LaneMenu target={target} frame={frame} />;
    case "prevented":
      return <PreventedMenu target={target} frame={frame} />;
    case "body":
      return <BodyMenu target={target} frame={frame} />;
    case "belt":
      return <BeltMenu target={target} frame={frame} />;
    case "megastructure":
      return <MegastructureMenu target={target} frame={frame} />;
    case "fleet":
    case "fleetRow":
      return <FleetMenu target={target} frame={frame} />;
    case "systemSpace":
      return <SceneSpaceMenu target={target} frame={frame} />;
    case "bodyRow":
      return <BodyRowMenu target={target} frame={frame} />;
    case "systemAdd":
      return <SystemAddMenu target={target} frame={frame} />;
    case "beltKinds":
      return <BeltKindMenu target={target} frame={frame} />;
    default:
      return target satisfies never;
  }
}
