import {
  fillChoiceHint,
  fillChoiceLabel,
  fillChoiceOf,
  fillKindOf,
  FILL_CHOICES,
  SHAPE_OPTIONS,
} from "../../../lib/shapes/shapeCopy";
import { SHAPE_KINDS, SHAPE_SPECS, specOf } from "../../../lib/shapes/specs";
import type { Shape, ShapeSettings } from "../../../lib/shapes/types";
import { iconTitle } from "../../../lib/toolCopy";
import { useT } from "../../../store/app/languageStore";
import { useToolStore } from "../../../store/toolStore";
import { Glyph } from "../../Glyph";
import { CheckOption } from "../toolFields";
import { RadioButtons } from "./RadioButtons";
import { Section, type SectionProps } from "./shapePanel";

function KindPicker({ shape }: { shape: Shape }) {
  const t = useT();
  const setShapeKind = useToolStore((s) => s.setShapeKind);
  return (
    <RadioButtons
      className="segmented shape-tiles"
      label={t("chrome.shape.kind")}
      value={shape.kind}
      onPick={setShapeKind}
      choices={SHAPE_KINDS.map((kind) => ({
        value: kind,
        name: t(SHAPE_SPECS[kind].label),
        title: iconTitle(SHAPE_SPECS[kind].label, SHAPE_SPECS[kind].hint),
        label: (
          <Glyph className="shape-glyph">
            <path d={SHAPE_SPECS[kind].glyph} />
          </Glyph>
        ),
      }))}
    />
  );
}

function FillPicker({ settings }: { settings: ShapeSettings }) {
  const t = useT();
  const setFill = useToolStore((s) => s.setFill);
  const setFillChoice = useToolStore((s) => s.setFillChoice);
  const fills = specOf(settings.shape).fills(settings.shape);
  const { fill } = settings;
  return (
    <>
      <RadioButtons
        className="segmented joined"
        label={t("chrome.shape.fill")}
        value={fillChoiceOf(fill)}
        onPick={setFillChoice}
        choices={FILL_CHOICES.filter((c) => fills.includes(fillKindOf(c))).map((c) => ({
          value: c,
          label: fillChoiceLabel(c),
          title: fillChoiceHint(c),
        }))}
      />
      {fill.kind !== "outline" && specOf(settings.shape).edgeRow && (
        <CheckOption
          copy={SHAPE_OPTIONS.edge}
          checked={fill.edge}
          onChange={(edge) => setFill({ ...fill, edge })}
        />
      )}
    </>
  );
}

export function KindSection({ section, panel }: SectionProps) {
  return (
    <Section section={section}>
      <KindPicker shape={panel.settings.shape} />
    </Section>
  );
}

export function FillSection({ section, panel }: SectionProps) {
  return (
    <Section section={section}>
      <FillPicker settings={panel.settings} />
    </Section>
  );
}
