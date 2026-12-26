import { useState, type FormEvent, type ReactNode } from "react";
import type { ScenarioProfile } from "../../generated/ScenarioProfile";
import type { MessageKey } from "../../lib/i18n";
import { useFileSessionStore } from "../../store/fileSessionStore";
import { useT } from "../../store/app/languageStore";
import { useLayoutStore } from "../../store/app/layoutStore";
import { savesHeld } from "../../store/file/fileSessionStore.saveGate";
import { usePaintModStore } from "../../store/file/paintModStore";
import { Glyph } from "../Glyph";
import { Dialog, DialogFrame } from "../Dialog";
import { HelpLink } from "../HelpLink";
import type { SelectChoice } from "../Select";
import { NumberField } from "../chrome/tools/NumberField";
import { RadioButtons } from "../chrome/tools/RadioButtons";
import { SelectField } from "../chrome/tools/SelectField";
import "./open.css";
import { PaintChoice } from "./PaintChoice";

const MAX_RADIUS = 460;
const DEFAULT_NAME = "new_galaxy";

/** The galaxy sizes the generator offers, by the radius each one lays out. */
const PRESETS = [
  { value: "tiny", label: "file.new_scenario.size_tiny", radius: 200 },
  { value: "small", label: "file.new_scenario.size_small", radius: 300 },
  { value: "medium", label: "file.new_scenario.size_medium", radius: 400 },
  { value: "large", label: "file.new_scenario.size_large", radius: 450 },
  { value: "huge", label: "file.new_scenario.size_huge", radius: 450 },
] as const;

type Preset = (typeof PRESETS)[number]["value"] | "custom";

const SIZE_CHOICES: readonly SelectChoice<Preset>[] = [
  ...PRESETS.map(({ value, label }) => ({ value, label })),
  { value: "custom", label: "file.new_scenario.size_custom" },
];

/** The shapes keep a quarter of the radius clear of stars; a new scenario starts there. */
const CORE_FRACTION = 0.25;

type Route = "blank" | "game";

/** The name and canvas size a blank scenario starts from, and the profile a new one is written under. */
type Blank = { name: string; radius: number; coreRadius: number; profile: ScenarioProfile };

const ROUTES: { id: Route; title: MessageKey; copy: MessageKey; primary: MessageKey }[] = [
  {
    id: "blank",
    title: "file.new_scenario.blank_title",
    copy: "file.new_scenario.blank_copy",
    primary: "file.new_scenario.blank_primary",
  },
  {
    id: "game",
    title: "file.new_scenario.game_title",
    copy: "file.new_scenario.game_copy",
    primary: "file.new_scenario.game_primary",
  },
];

const GAME_STEPS: MessageKey[] = [
  "file.new_scenario.game_step_start",
  "file.new_scenario.game_step_open",
];

const DOTS = [3.2, 8, 12.8];

function glyphOf(route: Route): ReactNode {
  switch (route) {
    case "blank":
      return (
        <Glyph className="route-icon">
          <g fill="currentColor" stroke="none">
            {DOTS.flatMap((cy) =>
              DOTS.map((cx) => <circle key={`${cx},${cy}`} cx={cx} cy={cy} r="1" />),
            )}
          </g>
        </Glyph>
      );
    case "game":
      return (
        <Glyph className="route-icon">
          <circle cx="8" cy="8" r="1.5" fill="currentColor" stroke="none" />
          <path d="M8 4.4c3.4 0 5.4 2.4 4.9 5.2-.4 2.4-2.6 4-5.3 3.9" />
          <path d="M8 11.6c-3.4 0-5.4-2.4-4.9-5.2.4-2.4 2.6-4 5.3-3.9" />
        </Glyph>
      );
  }
}

/** The two ways to start, as a radio group: arrows move the choice, Enter and Space take it. */
export function RouteCards({ route, onRoute }: { route: Route; onRoute: (route: Route) => void }) {
  const t = useT();
  return (
    <RadioButtons
      className="route-cards"
      buttonClassName="route-card"
      label={t("file.new_scenario.how_to_start")}
      value={route}
      onPick={onRoute}
      choices={ROUTES.map((r) => ({
        value: r.id,
        label: (
          <>
            <span className="route-head">
              {glyphOf(r.id)}
              <span className="route-title">{t(r.title)}</span>
            </span>
            <span className="muted">{t(r.copy)}</span>
          </>
        ),
      }))}
    />
  );
}

/** What starting from a game save asks of the user before that file exists. */
export function RouteHelp() {
  const t = useT();
  return (
    <div className="route-help">
      <ol className="route-steps">
        {GAME_STEPS.map((step) => (
          <li key={step}>{t(step)}</li>
        ))}
      </ol>
      <PaintChoice />
    </div>
  );
}

/**
 * The primary action of each route; a blank scenario needs a name before it has one. The form goes
 * once its scenario starts to open, so cancelling on the way keeps what was typed.
 */
function start(route: Route, blank: Blank): void {
  if (route === "blank" && blank.name === "") return;
  const file = useFileSessionStore.getState();
  switch (route) {
    case "blank":
      void file.newScenario(blank.name, blank.radius, blank.coreRadius, blank.profile);
      break;
    case "game":
      void file.pickAndOpen("scenario", blank.profile);
      break;
  }
}

/** Whether the open file is being saved, as on the way to the new one: too late to cancel that. */
const useSaving = () => useFileSessionStore((s) => s.saving || savesHeld(s));

function RouteFoot({ route, blank }: { route: Route; blank: Blank }) {
  const t = useT();
  const saving = useSaving();
  return (
    <>
      <button
        type="button"
        disabled={saving}
        onClick={() => useLayoutStore.getState().hideScenarioDialog()}
      >
        {t("file.new_scenario.cancel")}
      </button>
      <button
        type="submit"
        className="primary"
        disabled={saving || (route === "blank" && blank.name === "")}
      >
        {t(ROUTES.find((r) => r.id === route)?.primary ?? "file.new_scenario.blank_primary")}
      </button>
    </>
  );
}

/** The dialog's title, body and buttons, as a form that takes the chosen route. */
export function ScenarioFrame({
  route,
  blank,
  children,
}: {
  route: Route;
  blank: Blank;
  children: ReactNode;
}) {
  const t = useT();
  const submit = (e: FormEvent) => {
    e.preventDefault();
    start(route, blank);
  };
  return (
    <DialogFrame
      title={t("file.new_scenario.title")}
      aside={<HelpLink place="newScenario" topic={t("file.new_scenario.help_topic")} />}
      onSubmit={submit}
      actions={<RouteFoot route={route} blank={blank} />}
    >
      {children}
    </DialogFrame>
  );
}

/** Where a scenario comes from: a canvas of your own, or a game's own galaxy. */
export function NewScenarioDialog() {
  const shown = useLayoutStore((s) => s.scenarioDialog);
  return shown ? <NewScenarioForm /> : null;
}

/** The dialog's form, mounted afresh each time it opens. */
function NewScenarioForm() {
  const t = useT();
  const hide = useLayoutStore((s) => s.hideScenarioDialog);
  const saving = useSaving();
  const [route, setRoute] = useState<Route>("blank");
  const [name, setName] = useState(DEFAULT_NAME);
  const [preset, setPreset] = useState<Preset>("medium");
  const [custom, setCustom] = useState(400);
  const [core, setCore] = useState<number | null>(null);
  const paint = usePaintModStore((s) => s.paintChoice);

  const radius =
    preset === "custom" ? custom : (PRESETS.find((p) => p.value === preset)?.radius ?? custom);
  // A smaller size chosen after the core was typed holds the core inside it.
  const coreRadius = Math.min(radius, core ?? Math.round(radius * CORE_FRACTION));
  const blank: Blank = {
    name: name.trim(),
    radius,
    coreRadius,
    profile: paint ? "paint_a_galaxy" : "plain",
  };

  const close = () => {
    if (!saving) hide();
  };

  return (
    <Dialog
      className="dialog"
      label={t("file.new_scenario.title")}
      onClose={close}
      onDismiss={close}
    >
      <ScenarioFrame route={route} blank={blank}>
        <RouteCards route={route} onRoute={setRoute} />
        {route === "blank" ? (
          <>
            <label className="field scenario-field">
              <span>{t("file.new_scenario.name")}</span>
              <span className="edit-field edit-text">
                <input
                  value={name}
                  required
                  onChange={(e) => setName(e.currentTarget.value)}
                  placeholder={DEFAULT_NAME}
                />
                <span className="edit-field-icon" aria-hidden="true">
                  ✎
                </span>
              </span>
            </label>
            <label className="field scenario-field">
              <span>{t("file.new_scenario.size")}</span>
              <SelectField<Preset> value={preset} choices={SIZE_CHOICES} onChange={setPreset} />
            </label>
            {preset === "custom" && (
              <label className="field scenario-field">
                <span>{t("file.new_scenario.radius")}</span>
                <NumberField
                  label={t("file.new_scenario.radius")}
                  range={{ min: 1, max: MAX_RADIUS }}
                  value={custom}
                  onApply={(n) => setCustom(Math.round(n))}
                />
              </label>
            )}
            <label className="field scenario-field">
              <span>{t("file.new_scenario.core_radius")}</span>
              <NumberField
                label={t("file.new_scenario.core_radius")}
                range={{ min: 0, max: radius }}
                value={coreRadius}
                onApply={(n) => setCore(Math.round(n))}
              />
            </label>
            <div className="muted">{t("file.new_scenario.radius_note")}</div>
            <PaintChoice />
          </>
        ) : (
          <RouteHelp />
        )}
      </ScenarioFrame>
    </Dialog>
  );
}
