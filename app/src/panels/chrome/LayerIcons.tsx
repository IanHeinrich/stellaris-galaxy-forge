import type { ReactNode } from "react";
import type { SpecialKind } from "../../generated/SpecialKind";
import type { LayerId } from "../../lib/visual/layerIds";
import { Glyph, NebulaMark, OwnerMark, StarMark } from "../Glyph";
import { HeightMark } from "../HeightMark";

function LayerGlyph({ children }: { children: ReactNode }) {
  return <Glyph className="layer-icon">{children}</Glyph>;
}

function FilledGlyph({ children }: { children: ReactNode }) {
  return (
    <svg
      className="layer-icon"
      viewBox="0 0 32 32"
      width="16"
      height="16"
      aria-hidden="true"
      focusable="false"
      fill="currentColor"
      stroke="none"
    >
      {children}
    </svg>
  );
}

function glyphOf(id: LayerId): ReactNode {
  switch (id) {
    case "lanes":
      return (
        <LayerGlyph>
          <path d="M3.2 11.2 8 5.2 12.8 9.2" />
          <circle cx="3.2" cy="11.2" r="1.7" fill="currentColor" stroke="none" />
          <circle cx="8" cy="5.2" r="1.7" fill="currentColor" stroke="none" />
          <circle cx="12.8" cy="9.2" r="1.7" fill="currentColor" stroke="none" />
        </LayerGlyph>
      );
    case "systems":
      return (
        <LayerGlyph>
          <StarMark />
        </LayerGlyph>
      );
    case "details":
      return (
        <LayerGlyph>
          <path d="M3 4.8h10M3 8h6.5M3 11.2h8.5" />
        </LayerGlyph>
      );
    case "orbitRadii":
      return (
        <LayerGlyph>
          <circle cx="8" cy="8" r="5.8" />
          <path d="M8 8 12.1 3.9" />
          <circle cx="8" cy="8" r="1.3" fill="currentColor" stroke="none" />
        </LayerGlyph>
      );
    case "megastructures":
      return (
        <LayerGlyph>
          <circle cx="8" cy="8" r="2.2" fill="currentColor" stroke="none" />
          <path d="M2.6 8a5.4 2.4 0 1 0 10.8 0a5.4 2.4 0 1 0-10.8 0" />
          <path d="M8 1.8v2.6M8 11.6v2.6" />
        </LayerGlyph>
      );
    case "colonies":
      return (
        <LayerGlyph>
          <path d="M4.6 13.6V2.4" />
          <path d="M4.6 3.2h7.2l-1.9 2.5 1.9 2.5H4.6Z" />
        </LayerGlyph>
      );
    case "heights":
      return (
        <LayerGlyph>
          <HeightMark />
        </LayerGlyph>
      );
    case "owners":
      return (
        <LayerGlyph>
          <OwnerMark />
        </LayerGlyph>
      );
    case "claims":
      return (
        <LayerGlyph>
          <circle cx="8" cy="8" r="5.4" strokeDasharray="2.4 2" />
          <circle cx="8" cy="8" r="1.9" fill="currentColor" stroke="none" />
        </LayerGlyph>
      );
    case "classes":
      return (
        <LayerGlyph>
          <circle cx="3.3" cy="8" r="1.2" fill="currentColor" stroke="none" />
          <circle cx="8" cy="8" r="2" fill="currentColor" stroke="none" />
          <circle cx="13" cy="8" r="2.9" fill="currentColor" stroke="none" />
        </LayerGlyph>
      );
    case "bypasses":
    case "day_one_bypasses":
      return (
        <LayerGlyph>
          <path d="M3.2 12 12.8 4" strokeDasharray="2.2 1.8" />
          <circle cx="3.2" cy="12" r="1.7" fill="currentColor" stroke="none" />
          <circle cx="12.8" cy="4" r="1.7" fill="currentColor" stroke="none" />
        </LayerGlyph>
      );
    case "waylines":
      return (
        <LayerGlyph>
          <path d="M4.6 8h6.8" strokeDasharray="2.4 1.6" strokeWidth="2.6" />
          <rect x="1.4" y="6.4" width="3.2" height="3.2" />
          <rect x="11.4" y="6.4" width="3.2" height="3.2" />
        </LayerGlyph>
      );
    case "special":
      return (
        <LayerGlyph>
          <circle cx="8" cy="8" r="6.2" />
          <StarMark scale={0.62} />
        </LayerGlyph>
      );
    case "precursors":
      return (
        <LayerGlyph>
          <path d="M9 2.3A5.8 5.8 0 0 1 13.45 10" />
          <path d="M12.44 11.73A5.8 5.8 0 0 1 3.56 11.73" />
          <path d="M2.55 10A5.8 5.8 0 0 1 7 2.3" />
          <circle cx="8" cy="8" r="1.3" fill="currentColor" stroke="none" />
        </LayerGlyph>
      );
    case "precursorRings":
      return (
        <LayerGlyph>
          <circle cx="8" cy="8" r="5.6" />
          <circle cx="8" cy="8" r="1.6" fill="currentColor" stroke="none" />
        </LayerGlyph>
      );
    case "initializers":
      return (
        <LayerGlyph>
          <circle cx="8" cy="8" r="2.3" fill="currentColor" stroke="none" />
          <path d="M8 1.6v2.2M8 12.2v2.2M1.6 8h2.2M12.2 8h2.2" />
          <path d="M3.9 3.9 5.4 5.4M10.6 10.6 12.1 12.1M12.1 3.9 10.6 5.4M5.4 10.6 3.9 12.1" />
        </LayerGlyph>
      );
    case "spawns":
      return (
        <LayerGlyph>
          <path d="M9.9 1.6V2.9" />
          <rect x="7.45" y="2.9" width="4.9" height="4.4" rx="1" />
          <circle cx="8.9" cy="5.1" r="0.62" fill="currentColor" stroke="none" />
          <circle cx="10.9" cy="5.1" r="0.62" fill="currentColor" stroke="none" />
          <path d="M7 11.9v-1a2.9 2.9 0 0 1 5.8 0v1" />
          <circle cx="5.6" cy="7.4" r="2.3" fill="currentColor" stroke="none" />
          <path d="M2.2 14.6v-1.7a3.4 3.4 0 0 1 6.8 0v1.7Z" fill="currentColor" stroke="none" />
        </LayerGlyph>
      );
    case "feZones":
      return (
        <LayerGlyph>
          <circle cx="10" cy="6" r="4.2" strokeDasharray="2 1.6" />
          <circle cx="3" cy="13" r="1.4" fill="currentColor" stroke="none" />
          <path d="M3.9 12.1 7 8.9" />
        </LayerGlyph>
      );
    case "marauders":
      return (
        <LayerGlyph>
          <path d="M3 3l8.6 8.6M13 3 4.4 11.6" />
          <path d="M2.6 13.4 4.4 11.6M13.4 13.4 11.6 11.6" />
          <path d="M2.2 10.4l1.4 1.4M13.8 10.4l-1.4 1.4" />
        </LayerGlyph>
      );
    case "mapBorder":
      return (
        <LayerGlyph>
          <rect x="2.6" y="2.6" width="10.8" height="10.8" strokeDasharray="2.2 1.6" />
        </LayerGlyph>
      );
    case "lCluster":
      return (
        <LayerGlyph>
          <circle cx="8" cy="8" r="5.4" strokeDasharray="2.2 1.6" />
          <path d="M6.4 5.4v5.2h3.2" />
        </LayerGlyph>
      );
    case "nebulae":
      return (
        <LayerGlyph>
          <NebulaMark />
        </LayerGlyph>
      );
    case "issues":
      return (
        <LayerGlyph>
          <path d="M8 2.6 14.2 13H1.8Z" />
          <path d="M8 6.6v3.2M8 11.6v.1" />
        </LayerGlyph>
      );
    case "watchlist":
      return (
        <LayerGlyph>
          <circle cx="8" cy="8" r="5.6" />
          <circle cx="8" cy="8" r="3" />
          <circle cx="8" cy="8" r="0.9" fill="currentColor" stroke="none" />
        </LayerGlyph>
      );
    case "highlights":
      return (
        <LayerGlyph>
          <path d="M8 2.4 13.6 8 8 13.6 2.4 8Z" />
        </LayerGlyph>
      );
    case "labels":
      return null;
    default:
      return id satisfies never;
  }
}

/** A layer's 16 px mark, drawn in `currentColor` so the toggle's state tints it. */
export function LayerIcon({ id }: { id: LayerId }) {
  if (id === "labels") return <span className="layer-text">Aa</span>;
  return <>{glyphOf(id)}</>;
}

function kindGlyph(kind: SpecialKind): ReactNode {
  switch (kind) {
    case "leviathan":
      return (
        <FilledGlyph>
          <path d="M16 2L18 5 16.5 8C21 3 27 2 30 7C27 11 24 9 22 12C20 15 18.5 13.5 17 16L16.5 18 16 18 19 21 21 24.5 18 26.5 15.5 24 15.5 18 15 16C13.5 13.5 12 15 10 12C8 9 5 11 2 7C5 2 11 3 15.5 8L14 5Z" />
        </FilledGlyph>
      );
    case "enclave":
      return (
        <FilledGlyph>
          <path
            d="M16 7.5A8.5 8.5 0 1 0 16 24.5A8.5 8.5 0 1 0 16 7.5ZM16 10A6 6 0 1 1 16 22A6 6 0 1 1 16 10Z"
            fillRule="evenodd"
          />
          <circle cx="16" cy="16" r="3" />
          <path d="M14.5 13 17.5 13 16 4Z" />
          <rect x="24.5" y="13.5" width="2" height="5" />
          <rect x="26.9" y="13.5" width="2" height="5" />
          <rect x="29.3" y="13.5" width="2" height="5" />
          <rect x="5.5" y="13.5" width="2" height="5" />
          <rect x="3.1" y="13.5" width="2" height="5" />
          <rect x="0.7" y="13.5" width="2" height="5" />
        </FilledGlyph>
      );
    case "marauder":
    case "holy_world":
    case "fallen_empire":
    case "landmark":
    case "unique":
    case "contingency":
    case "horizon_signal":
    case "cutholoid":
      return (
        <LayerGlyph>
          <StarMark />
        </LayerGlyph>
      );
    default:
      return kind satisfies never;
  }
}

/** A point-of-interest kind's 16 px mark, drawn in `currentColor`. */
export function KindIcon({ kind }: { kind: SpecialKind }) {
  return <>{kindGlyph(kind)}</>;
}
