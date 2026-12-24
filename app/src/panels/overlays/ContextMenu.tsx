import { useEffect, useLayoutEffect, useRef, useState } from "react";
import { useMapChromeStore, type ContextMenu as MenuAt } from "../../store/mapChromeStore";
import { useOutsidePress } from "../useOutsidePress";
import { menuItems, menuKeyDown } from "../menuKeys";
import { BeltMenu } from "./contextMenu/BeltMenu";
import { BodyMenu } from "./contextMenu/BodyMenu";
import { BodyRowMenu } from "./contextMenu/BodyRowMenu";
import { FeZoneMenu } from "./contextMenu/FeZoneMenu";
import { FleetMenu } from "./contextMenu/FleetMenu";
import { LaneMenu } from "./contextMenu/LaneMenu";
import { MegastructureMenu } from "./contextMenu/MegastructureMenu";
import type { Frame } from "./contextMenu/MenuFrame";
import { NebulaMenu } from "./contextMenu/NebulaMenu";
import { PreventedMenu } from "./contextMenu/PreventedMenu";
import { SceneSpaceMenu } from "./contextMenu/SceneSpaceMenu";
import { SpaceMenu } from "./contextMenu/SpaceMenu";
import { SystemMenu } from "./contextMenu/SystemMenu";
import "./overlays.css";

const EDGE_PX = 8;

/**
 * The gesture model's right-click menu (ADR 0003), anchored in `.map-area` pixels and moved in
 * where it would run past the right or the bottom of the map area.
 */
export function ContextMenu() {
  const contextMenu = useMapChromeStore((s) => s.contextMenu);
  const closeContextMenu = useMapChromeStore((s) => s.closeContextMenu);
  const ref = useRef<HTMLDivElement>(null);
  const [moved, setMoved] = useState<{ menu: MenuAt; left: number; top: number } | null>(null);

  useOutsidePress(contextMenu !== null, closeContextMenu, ref);
  useEffect(() => {
    if (contextMenu) menuItems(ref.current)[0]?.focus();
  }, [contextMenu]);
  useLayoutEffect(() => {
    const el = ref.current;
    const area = el?.parentElement;
    if (!contextMenu || !el || !area) return;
    const { x, y } = contextMenu;
    const rightmost = area.clientWidth - EDGE_PX - el.offsetWidth;
    const lowest = area.clientHeight - EDGE_PX - el.offsetHeight;
    if (x > rightmost || y > lowest) {
      setMoved({
        menu: contextMenu,
        left: x > rightmost ? Math.max(EDGE_PX, rightmost) : x,
        top: y > lowest ? Math.max(EDGE_PX, lowest) : y,
      });
    }
  }, [contextMenu]);

  const onKeyDown = (e: React.KeyboardEvent) => {
    menuKeyDown(ref.current, e);
  };

  if (!contextMenu) return null;
  const { target } = contextMenu;
  const { left, top } =
    moved?.menu === contextMenu ? moved : { left: contextMenu.x, top: contextMenu.y };
  // Its own width, or the edge squeezes it narrow before it can be measured.
  const frame: Frame = { ref, onKeyDown, style: { left, top, width: "max-content" } };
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
    default:
      return target satisfies never;
  }
}
