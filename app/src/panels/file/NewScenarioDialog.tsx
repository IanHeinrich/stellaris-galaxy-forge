import { useState, type FormEvent, type KeyboardEvent, type ReactNode } from "react";
import type { ScenarioProfile } from "../../generated/ScenarioProfile";
import type { MessageKey } from "../../lib/i18n";
import { useFileSessionStore } from "../../store/fileSessionStore";
import { useT } from "../../store/app/languageStore";
import { useLayoutStore } from "../../store/app/layoutStore";
import { usePaintModStore } from "../../store/file/paintModStore";
import { Glyph } from "../Glyph";
import { Dialog, DialogFrame } from "../Dialog";
import { HelpLink } from "../HelpLink";
import "./open.css";
import { PaintChoice } from "./PaintChoice";

const MAX_RADIUS = 460;
const DEFAULT_NAME = "new_galaxy";

/** The galaxy sizes the generator offers, by the radius each one lays out. */
const PRESETS: { id: string; label: MessageKey; radius: number }[] = [
  { id: "tiny", label: "file.new_scenario.size_tiny", radius: 200 },
  { id: "small", label: "file.new_scenario.size_small", radius: 300 },
  { id: "medium", label: "file.new_scenario.size_medium", radius: 400 },
  { id: "large", label: "file.new_scenario.size_large", radius: 450 },
  { id: "huge", label: "file.new_scenario.size_huge", radius: 450 },
];

function clampRadius(radius: number): number {
  if (!Number.isFinite(radius)) return MAX_RADIUS;
  return Math.min(MAX_RADIUS, Math.max(1, Math.round(radius)));
}

/** The shapes keep a quarter of the radius clear of stars; a new scenario starts there. */
const CORE_FRACTION = 0.25;

function clampCore(core: number, radius: number): number {
  if (!Number.isFinite(core)) return 0;
  return Math.min(radius, Math.max(0, Math.round(core)));
}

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

const ARROW: Record<string, number | undefined> = {
  ArrowRight: 1,
  ArrowDown: 1,
  ArrowLeft: -1,
  ArrowUp: -1,
};

/** The two ways to start, as a radio group: arrows move the choice, Enter and Space take it. */
export function RouteCards({ route, onRoute }: { route: Route; onRoute: (route: Route) => void }) {
  const t = useT();
  const onKeyDown = (e: KeyboardEvent<HTMLDivElement>) => {
    const step = ARROW[e.key];
    if (step === undefined) return;
    e.preventDefault();
    const at = ROUTES.findIndex((r) => r.id === route);
    const next = ROUTES[(at + step + ROUTES.length) % ROUTES.length].id;
    onRoute(next);
    e.currentTarget.querySelector<HTMLElement>(`[data-route="${next}"]`)?.focus();
  };

  return (
    <div
      className="route-cards"
      role="radiogroup"
      aria-label={t("file.new_scenario.how_to_start")}
      onKeyDown={onKeyDown}
    >
      {ROUTES.map((r) => (
        <button
          key={r.id}
          type="button"
          role="radio"
          aria-checked={route === r.id}
          data-route={r.id}
          className="route-card"
          onClick={() => onRoute(r.id)}
        >
          <span className="route-head">
            {glyphOf(r.id)}
            <span className="route-title">{t(r.title)}</span>
          </span>
          <span className="muted">{t(r.copy)}</span>
        </button>
      ))}
    </div>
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

/** The primary action of each route; a blank scenario needs a name before it has one. */
function start(route: Route, blank: Blank): void {
  if (route === "blank" && blank.name === "") return;
  const file = useFileSessionStore.getState();
  useLayoutStore.getState().hideScenarioDialog();
  switch (route) {
    case "blank":
      void file.newScenario(blank.name, blank.radius, blank.coreRadius, blank.profile);
      break;
    case "game":
      void file.pickAndOpen("scenario", blank.profile);
      break;
  }
}

function RouteFoot({ route, blank }: { route: Route; blank: Blank }) {
  const t = useT();
  return (
    <>
      <button type="button" onClick={() => useLayoutStore.getState().hideScenarioDialog()}>
        {t("file.new_scenario.cancel")}
      </button>
      <button type="submit" className="primary" disabled={route === "blank" && blank.name === ""}>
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
  const [route, setRoute] = useState<Route>("blank");
  const [name, setName] = useState(DEFAULT_NAME);
  const [preset, setPreset] = useState("medium");
  const [custom, setCustom] = useState(400);
  const [core, setCore] = useState<number | null>(null);
  const paint = usePaintModStore((s) => s.paintChoice);

  const radius =
    preset === "custom" ? clampRadius(custom) : (PRESETS.find((p) => p.id === preset)?.radius ?? 0);
  const coreRadius = clampCore(core ?? radius * CORE_FRACTION, radius);
  const blank: Blank = {
    name: name.trim(),
    radius,
    coreRadius,
    profile: paint ? "paint_a_galaxy" : "plain",
  };

  return (
    <Dialog className="dialog" label={t("file.new_scenario.title")} onClose={hide} onDismiss={hide}>
      <ScenarioFrame route={route} blank={blank}>
        <RouteCards route={route} onRoute={setRoute} />
        {route === "blank" ? (
          <>
            <label className="field">
              <span>{t("file.new_scenario.name")}</span>
              <input
                value={name}
                required
                onChange={(e) => setName(e.currentTarget.value)}
                placeholder={DEFAULT_NAME}
              />
            </label>
            <label className="field">
              <span>{t("file.new_scenario.size")}</span>
              <select value={preset} onChange={(e) => setPreset(e.currentTarget.value)}>
                {PRESETS.map((p) => (
                  <option key={p.id} value={p.id}>
                    {t(p.label)}
                  </option>
                ))}
                <option value="custom">{t("file.new_scenario.size_custom")}</option>
              </select>
            </label>
            {preset === "custom" && (
              <label className="field">
                <span>{t("file.new_scenario.radius")}</span>
                <input
                  type="number"
                  min={1}
                  max={MAX_RADIUS}
                  value={custom}
                  onChange={(e) => setCustom(e.currentTarget.valueAsNumber)}
                />
              </label>
            )}
            <label className="field">
              <span>{t("file.new_scenario.core_radius")}</span>
              <input
                type="number"
                min={0}
                max={radius}
                value={coreRadius}
                onChange={(e) => setCore(e.currentTarget.valueAsNumber)}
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
