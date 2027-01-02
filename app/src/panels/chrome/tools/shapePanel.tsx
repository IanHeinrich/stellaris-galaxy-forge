import type { ReactNode } from "react";
import type { PlacementPath, PlacementRules } from "../../../lib/placement/rules";
import {
  SHAPE_SECTION_HEADINGS,
  SHAPE_SECTIONS,
  type ShapeSection,
} from "../../../lib/shapes/shapeCopy";
import type { StarChoice } from "../../../lib/shapes/stars";
import type { PendingShape, ShapePurpose, ShapeSettings } from "../../../lib/shapes/types";
import { useT } from "../../../store/app/languageStore";
import { OptionsSection } from "../toolFields";

type Arranging = Extract<ShapePurpose, { kind: "arrange" }>;

/** What the sections read: the settings shown, the pending shape, and where it goes. */
export interface ShapePanel {
  settings: ShapeSettings;
  pending: PendingShape | null;
  path: PlacementPath;
  rules: PlacementRules;
  arranging: Arranging | null;
  stars: StarChoice;
  skipNear: boolean;
}

export interface SectionProps {
  section: ShapeSection;
  panel: ShapePanel;
}

/** One section of the options under its heading; the first heading carries the tool's help link. */
export function Section({ section, children }: { section: ShapeSection; children: ReactNode }) {
  const t = useT();
  return (
    <OptionsSection
      heading={t(SHAPE_SECTION_HEADINGS[section])}
      helpFor={section === SHAPE_SECTIONS[0] ? "shape" : undefined}
    >
      {children}
    </OptionsSection>
  );
}
