import { useRef, useState, type RefObject } from "react";
import type { DocumentKind } from "../../generated/DocumentKind";
import type { SpecialKind } from "../../generated/SpecialKind";
import { documentCapabilities } from "../../lib/capabilities";
import type { MessageKey } from "../../lib/i18n";
import { KIND_ORDER, kindOrder, kindTitle } from "../../lib/special";
import { barShows, layerKey } from "../../lib/visual/barMode";
import { LAYER_GROUPS, LAYER_LABELS, type LayerId } from "../../lib/visual/layerIds";
import { initializerCounts, type InitializerCount } from "../../lib/initializer/initializerLabels";
import {
  groupsFor,
  kindVisible,
  splitsBySource,
  type Group,
  type Source,
} from "../../lib/visual/layerGroups";
import { NO_PRECURSOR, type PrecursorRegion } from "../../lib/empires/precursors";
import { empireName, heldKeys, heldName, precursorNames } from "../../lib/empires/empirePrecursors";
import { toCss } from "../../lib/visual/color";
import { NO_PRECURSOR_COLOR, precursorColor } from "../../lib/visual/precursorColors";
import { KIND_STYLE } from "../../lib/visual/specialStyle";
import { useFileSessionStore } from "../../store/fileSessionStore";
import { useGalaxyStore } from "../../store/galaxyStore";
import { useGameDataStore } from "../../store/gameDataStore";
import { useT, useTextMemo } from "../../store/app/languageStore";
import { useMapChromeStore } from "../../store/mapChromeStore";
import { usePrecursors, useOpenedPrecursors } from "../../store/precursors";
import {
  useEmpirePrecursors,
  useEmpirePrecursorStore,
} from "../../store/empires/empirePrecursorStore";
import { useDiplomacyMapStore } from "../../store/empires/diplomacyMapStore";
import { useRegistry } from "../../store/gameData/registryReads";
import { useBarMode } from "../../store/sceneStore";
import "./chrome.css";
import { InitializerLegend, LEGEND_LABEL } from "./InitializerLegend";
import { LayerIcon } from "./LayerIcons";
import {
  MASTER_KEYS,
  MASTER_LAYERS_LABEL,
  MASTER_PILL,
  kindsLabel,
  sourced,
  useDocument,
  useGroupPressed,
  useKind,
  useLayerSwitch,
  useScriptsReady,
  useShownLayers,
  useSplit,
  type Pressed,
} from "./layerState";
import { Eye, EyeRow, Menu } from "./Menu";

/** How much of the points of interest is drawn: every kind, none, or some. */
function useKindsPressed(): Pressed {
  const on = useMapChromeStore((s) => KIND_ORDER.filter((kind) => kindVisible(s, kind)).length);
  if (on === 0) return "false";
  return on === KIND_ORDER.length ? "true" : "mixed";
}

function LayerRow({ id, source, dead }: { id: LayerId; source?: Source; dead?: string }) {
  const t = useT();
  const { on, toggle } = useLayerSwitch(id);
  const key = layerKey(id, useBarMode());
  return (
    <EyeRow
      className={sourced("menu-item", source ?? null)}
      pressed={on}
      disabled={dead !== undefined}
      title={dead}
      onClick={toggle}
    >
      <LayerIcon id={id} />
      <span>{t(LAYER_LABELS[id])}</span>
      {key > 0 && <kbd>{key}</kbd>}
    </EyeRow>
  );
}

/** The points-of-interest row turns every kind on, or every kind off once they all are. */
function AllKindsRow({ source, dead }: { source?: Source; dead?: string }) {
  const t = useT();
  const toggleAllKinds = useMapChromeStore((s) => s.toggleAllKinds);
  const pressed = useKindsPressed();
  const key = layerKey("special", useBarMode());
  return (
    <EyeRow
      className={sourced("menu-item", source ?? null)}
      pressed={pressed}
      disabled={dead !== undefined}
      title={dead}
      onClick={toggleAllKinds}
    >
      <LayerIcon id="special" />
      <span>{t(LAYER_LABELS.special)}</span>
      {key > 0 && <kbd>{key}</kbd>}
    </EyeRow>
  );
}

/** The master row: one switch for every layer and kind its source decides, on its own key. */
function MasterPill({ group, dead }: { group: Group; dead?: string }) {
  const t = useT();
  const pressed = useGroupPressed(group);
  const toggleGroup = useMapChromeStore((s) => s.toggleGroup);
  return (
    <button
      type="button"
      role="menuitemcheckbox"
      className={sourced("master-pill", group.source)}
      aria-checked={pressed}
      aria-label={t(MASTER_LAYERS_LABEL[group.source])}
      disabled={dead !== undefined}
      title={
        dead ??
        t("chrome.shortcut.titled", {
          label: t(MASTER_LAYERS_LABEL[group.source]),
          key: MASTER_KEYS[group.source],
        })
      }
      onClick={() => toggleGroup(group.source)}
    >
      <kbd>{MASTER_KEYS[group.source]}</kbd>
      <span>{t(MASTER_PILL)}</span>
    </button>
  );
}

function KindRow({ kind, source, dead }: { kind: SpecialKind; source?: Source; dead?: string }) {
  const on = useMapChromeStore((s) => kindVisible(s, kind));
  const toggleKind = useMapChromeStore((s) => s.toggleKind);
  return (
    <EyeRow
      className={sourced("menu-item sub", source ?? null)}
      pressed={on}
      disabled={dead !== undefined}
      title={dead ?? kindTitle(kind)}
      onClick={() => toggleKind(kind)}
    >
      <span className="muted">{kindsLabel(kind)}</span>
      <span className="swatch" style={{ background: toCss(KIND_STYLE[kind].color) }} />
    </EyeRow>
  );
}

/** Every kind there is, in the order the open document counts them in. */
function useKindOrder(): SpecialKind[] {
  return kindOrder(useGameDataStore((s) => s.counts));
}

function KindRows({ source, dead }: { source?: Source; dead?: string }) {
  return (
    <>
      {useKindOrder().map((kind) => (
        <KindRow key={kind} kind={kind} source={source} dead={dead} />
      ))}
    </>
  );
}

/**
 * A precursor's legend row: its eye shows or hides the region, and the rest of the row shows
 * that region alone, or every region again once it already is.
 */
function PrecursorRow({ region }: { region: PrecursorRegion }) {
  const t = useT();
  const { key, name, index, count } = region;
  const on = useMapChromeStore((s) => !s.hiddenPrecursors.has(key));
  const soloed = useMapChromeStore((s) => s.soloPrecursor === key) && on;
  const togglePrecursor = useMapChromeStore((s) => s.togglePrecursor);
  const toggleSoloPrecursor = useMapChromeStore((s) => s.toggleSoloPrecursor);
  return (
    <div className="menu-row menu-eye-row">
      <button
        type="button"
        role="menuitemcheckbox"
        className="menu-item"
        aria-checked={on}
        aria-label={t(on ? "chrome.layers.hide_region" : "chrome.layers.show_region", { name })}
        title={t(on ? "chrome.layers.hide_region" : "chrome.layers.show_region", { name })}
        onClick={() => togglePrecursor(key)}
      >
        <Eye pressed={on ? "true" : "false"} />
      </button>
      <button
        type="button"
        role="menuitemcheckbox"
        className="menu-item"
        aria-checked={soloed}
        title={
          soloed
            ? t("chrome.layers.show_every_region")
            : t("chrome.layers.show_only_region", { name })
        }
        onClick={() => toggleSoloPrecursor(key)}
      >
        {soloed ? <strong>{name}</strong> : <span className="muted">{name}</span>}
        <span className="count">{count}</span>
        <span className="swatch" style={{ background: toCss(precursorColor(index)) }} />
      </button>
    </div>
  );
}

/** The systems in no precursor's region: an eye alone, as there is no region to show. */
function NoPrecursorRow({ count }: { count: number }) {
  const t = useT();
  const on = useMapChromeStore((s) => !s.hiddenPrecursors.has(NO_PRECURSOR));
  const togglePrecursor = useMapChromeStore((s) => s.togglePrecursor);
  return (
    <EyeRow className="menu-item sub" pressed={on} onClick={() => togglePrecursor(NO_PRECURSOR)}>
      <span className="muted">{t("chrome.layers.no_precursor")}</span>
      <span className="count">{count}</span>
      <span className="swatch" style={{ background: toCss(NO_PRECURSOR_COLOR) }} />
    </EyeRow>
  );
}

/**
 * Each human empire's precursors as a field above the legend, labelled "Your precursor" when there
 * is one human empire: it opens the empire's page at the Precursors block and closes the menu.
 */
function EmpirePrecursorLines({ onOpen }: { onOpen?: () => void }) {
  const t = useT();
  const read = useEmpirePrecursors();
  const regions = useOpenedPrecursors();
  const countries = useGalaxyStore((s) => s.countries);
  const names = precursorNames(regions);
  const empires = read?.empires ?? [];
  if (empires.length === 0) return null;
  return (
    <>
      {empires.map(({ country, held }) => {
        const empire = empireName(countries, country);
        const keys = heldKeys(held);
        const indexOf = new Map(regions.map((region) => [region.key, region.index]));
        return (
          <button
            key={country}
            type="button"
            role="menuitem"
            className="menu-item sub empire-precursor"
            title={t("chrome.layers.open_precursors", { empire })}
            onClick={() => {
              useEmpirePrecursorStore.getState().openBlock(country, empire);
              onOpen?.();
            }}
          >
            <span className="empire-precursor-label">
              {empires.length > 1
                ? empire
                : t(
                    keys.length > 1
                      ? "chrome.layers.your_precursors"
                      : "chrome.layers.your_precursor",
                  )}
            </span>
            <span className="edit-field empire-precursor-field">
              <span className="empire-precursor-names">
                {keys.length === 0 ? (
                  <span className="empire-precursor-held">{heldName(held, names)}</span>
                ) : (
                  keys.map((key) => {
                    const index = indexOf.get(key);
                    return (
                      <span key={key} className="empire-precursor-held">
                        {index !== undefined && (
                          <span
                            className="swatch"
                            style={{ background: toCss(precursorColor(index)) }}
                          />
                        )}
                        {names.get(key) ?? key}
                      </span>
                    );
                  })
                )}
              </span>
              <span className="edit-pencil" aria-hidden="true">
                ✎
              </span>
            </span>
          </button>
        );
      })}
      <div className="menu-rule" />
    </>
  );
}

/** The switch for the rings round each member system, under the Precursors layer it draws with. */
function PrecursorRingsRow() {
  const t = useT();
  const { on, toggle } = useLayerSwitch("precursorRings");
  return (
    <EyeRow className="menu-item sub" pressed={on} onClick={toggle}>
      <span className="muted">{t(LAYER_LABELS.precursorRings)}</span>
    </EyeRow>
  );
}

/** The switch for colouring the empires by diplomacy, under the layer that draws them. */
function DiplomacyRow() {
  const t = useT();
  const empires = useMapChromeStore((s) => s.layers.owners);
  const on = useDiplomacyMapStore((s) => s.shown !== null) && empires;
  const { show, hide } = useDiplomacyMapStore.getState();
  return (
    <EyeRow className="menu-item sub" pressed={on} onClick={() => (on ? hide() : show())}>
      <span className="muted">{t("diplomacy.map.layer")}</span>
    </EyeRow>
  );
}

/** The human empires' precursors, the rings' switch, then every precursor in the install's order, then the systems in none. */
function PrecursorRows({ onOpen }: { onOpen?: () => void }) {
  const { legend, none } = usePrecursors();
  return (
    <>
      <EmpirePrecursorLines onOpen={onOpen} />
      <PrecursorRingsRow />
      {legend.map((region) => (
        <PrecursorRow key={region.key} region={region} />
      ))}
      {none > 0 && <NoPrecursorRow count={none} />}
    </>
  );
}

/** The keys the open document carries, with their counts; the row and the legend share them. */
function useInitializerCounts(): InitializerCount[] {
  const systems = useGalaxyStore((s) => s.systems);
  return useTextMemo(() => initializerCounts(systems.values()), [systems]);
}

/** The Initializer keys row: its own toggle, and the chevron that opens the legend beside it. */
function InitializerKeysRow({
  source,
  dead,
  anchor,
  legend,
  open,
  onToggle,
}: {
  source?: Source;
  dead?: string;
  anchor: RefObject<HTMLDivElement | null>;
  legend: boolean;
  open: boolean;
  onToggle: () => void;
}) {
  const t = useT();
  return (
    <div className="menu-row" ref={anchor}>
      <LayerRow id="initializers" source={source} dead={dead} />
      {legend && (
        <button
          type="button"
          role="menuitem"
          className="menu-chevron"
          aria-label={t(LEGEND_LABEL)}
          aria-haspopup="dialog"
          aria-expanded={open}
          title={t(LEGEND_LABEL)}
          onClick={onToggle}
        >
          {open ? "◂" : "▸"}
        </button>
      )}
    </div>
  );
}

interface MenuGroup {
  label: MessageKey;
  group?: Group;
  layers: readonly LayerId[];
}

/** The menu's sections: the map's own groups, or the sources once a scenario splits them. */
function menuGroups(registered: ReadonlySet<LayerId>, kind: DocumentKind | null): MenuGroup[] {
  const listed = LAYER_GROUPS.flatMap((group) => group.layers);
  const groups: MenuGroup[] = splitsBySource(kind)
    ? groupsFor(kind).map((group) => ({
        label: group.label,
        group,
        layers: listed.filter((id) => group.layers.includes(id)),
      }))
    : LAYER_GROUPS.map((group) => ({ label: group.label, layers: group.layers }));
  return groups
    .map((group) => ({ ...group, layers: group.layers.filter((id) => registered.has(id)) }))
    .filter((group) => group.layers.length > 0);
}

/** Every layer the map can draw, grouped, scrolling within the window, the reset at its foot. */
export function LayersMenuBody({ close }: { close?: () => void } = {}) {
  const t = useT();
  const resetLayers = useMapChromeStore((s) => s.resetLayers);
  const keysOn = useMapChromeStore((s) => s.layers.initializers);
  const precursorsOn = useMapChromeStore((s) => s.layers.precursors);
  const registered = useShownLayers();
  const mode = useBarMode();
  const diplomacy = useFileSessionStore((s) => documentCapabilities(s).empires);
  const kind = useKind();
  const split = useSplit();
  const ready = useScriptsReady();
  const counts = useInitializerCounts();
  const anchor = useRef<HTMLDivElement>(null);
  const [open, setOpen] = useState(false);

  useRegistry("initializers", keysOn);

  const reset = () => {
    resetLayers();
    useDiplomacyMapStore.getState().hide();
  };
  const dead = split && !ready;
  const groups = menuGroups(registered, kind);
  const legend = keysOn && counts.length > 0;
  return (
    <>
      <div className="menu-body">
        {groups.map((group) => {
          const deadTitle = dead && group.group?.needsGameData ? group.group.deadTitle : undefined;
          const off = deadTitle === undefined ? undefined : t(deadTitle);
          const source = group.group?.source;
          return (
            <div key={group.label}>
              <div className={sourced("menu-section", source ?? null)}>
                {t(group.label)}
                {group.group?.master && barShows(mode, "masters") && (
                  <MasterPill group={group.group} dead={off} />
                )}
              </div>
              {group.layers.map((id) => (
                <div key={id}>
                  {id === "special" ? (
                    <AllKindsRow source={source} dead={off} />
                  ) : id === "initializers" ? (
                    <InitializerKeysRow
                      source={source}
                      dead={off}
                      anchor={anchor}
                      legend={legend}
                      open={open}
                      onToggle={() => setOpen(!open)}
                    />
                  ) : (
                    <LayerRow id={id} source={source} dead={off} />
                  )}
                  {id === "special" && <KindRows source={source} dead={off} />}
                  {id === "owners" && diplomacy && <DiplomacyRow />}
                  {id === "precursors" && precursorsOn && <PrecursorRows onOpen={close} />}
                </div>
              ))}
            </div>
          );
        })}
      </div>
      {open && legend && (
        <InitializerLegend counts={counts} anchor={anchor} onClose={() => setOpen(false)} />
      )}
      <div className="menu-rule" />
      <button type="button" role="menuitem" className="menu-item" onClick={reset}>
        {t("chrome.layers.reset")}
      </button>
    </>
  );
}

/** Every layer the map can draw, behind the "Layers" button after the bar's layer toggles. */
export function LayersMenu() {
  const t = useT();
  const document = useDocument();
  if (!document) return null;
  return (
    <div className="layers-menu">
      <Menu label={t("chrome.layers.menu")} align="right">
        {(close) => <LayersMenuBody close={close} />}
      </Menu>
    </div>
  );
}
