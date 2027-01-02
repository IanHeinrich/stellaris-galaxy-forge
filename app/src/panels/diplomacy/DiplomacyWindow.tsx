import { useMemo, useRef, useState } from "react";
import type { OtherEmpire } from "../../generated/OtherEmpire";
import {
  FILTERS,
  groupedEmpires,
  shownEmpires,
  type DiplomacyFilter,
} from "../../lib/empires/diplomacy";
import { valueOf } from "../../lib/read";
import { useT } from "../../store/app/languageStore";
import { countryNameIn, useCountryName } from "../../store/browserRows";
import { useDiplomacyMapStore } from "../../store/empires/diplomacyMapStore";
import { useGalaxyStore } from "../../store/galaxyStore";
import { useGameDataStore } from "../../store/gameDataStore";
import { retryPage, usePage } from "../../store/pages/usePage";
import { useDiplomacyStore } from "../../store/pickers/diplomacyStore";
import { WindowFrame } from "../browseDialog/WindowFrame";
import { columnsOf, groupedGridStep } from "../gridKeys";
import { ReadLine } from "../ReadLine";
import { EditFoot } from "../browseDialog/EditFoot";
import { BetweenTwo } from "./BetweenTwo";
import { EmpireTile } from "./EmpireTile";
import { TiesStrip } from "./TiesStrip";
import "./diplomacy.css";

const NO_EMPIRES: readonly OtherEmpire[] = [];
const tileId = (country: number | string) => `dip-tile-${country}`;

/** Which of the empires the tiles show, with how many each leaves. */
function Filters({
  empires,
  filter,
  onFilter,
}: {
  empires: readonly OtherEmpire[];
  filter: DiplomacyFilter;
  onFilter: (filter: DiplomacyFilter) => void;
}) {
  const t = useT();
  return (
    <div className="dip-filters" role="group" aria-label={t("diplomacy.filter.label")}>
      {(Object.keys(FILTERS) as DiplomacyFilter[]).map((each) => (
        <button
          key={each}
          type="button"
          aria-pressed={each === filter}
          onClick={() => onFilter(each)}
        >
          {t(FILTERS[each].name, { count: String(empires.filter(FILTERS[each].keeps).length) })}
        </button>
      ))}
    </div>
  );
}

/** The window on how `country` stands with the empires it has met, which opens on `first`. */
function Shown({ country, first }: { country: number; first: number | null }) {
  const t = useT();
  const close = useDiplomacyStore((s) => s.close);
  const countries = useGalaxyStore((s) => s.countries);
  const names = useGameDataStore((s) => s.names);
  const name = useCountryName(country);
  const page = usePage("diplomacy", country);
  const view = valueOf(page) ?? null;
  const empires = view?.empires ?? NO_EMPIRES;
  const [filter, setFilter] = useState<DiplomacyFilter>("all");
  const [query, setQuery] = useState("");
  const [picked, setPicked] = useState(first);
  const grid = useRef<HTMLDivElement>(null);

  const groups = useMemo(
    () =>
      groupedEmpires(shownEmpires(empires, filter, query, (id) => countryNameIn(countries, id))),
    // The names are read from the game data's as well.
    // eslint-disable-next-line react-hooks/exhaustive-deps
    [empires, filter, query, countries, names],
  );
  const shown = groups.flatMap((group) => group.empires);
  // The pick stays while the search hides it, and comes back with it.
  const active = shown.find((each) => each.country === picked) ?? shown.at(0) ?? null;
  const tileStep = (key: string, arrow: string) => {
    const tiles = grid.current?.querySelector<HTMLElement>(".dip-tiles");
    const runs = groups.map((group) => ({
      items: group.empires.map((each) => ({ key: String(each.country) })),
    }));
    return groupedGridStep(runs, key, arrow, tiles ? columnsOf(tiles) : 1);
  };
  const showOnMap = () => {
    useDiplomacyMapStore.getState().closeGrid();
    useDiplomacyMapStore.getState().show(country);
    close();
  };
  const highlight = (key: string) => {
    setPicked(Number(key));
    document.getElementById(tileId(key))?.scrollIntoView({ block: "nearest" });
  };

  return (
    <WindowFrame<string>
      title={name === null ? t("diplomacy.title_unnamed") : t("diplomacy.title", { empire: name })}
      className="dip"
      place="centre"
      onClose={close}
      search={{ label: t("diplomacy.search"), query, onQuery: setQuery }}
      keyboard={{
        kind: "list",
        list: {
          keys: shown.map((each) => String(each.country)),
          highlighted: active === null ? null : String(active.country),
          onHighlight: highlight,
          onChoose: () => undefined,
          tileStep,
        },
      }}
      foot={<EditFoot onDone={close} />}
    >
      {view === null ? (
        <ReadLine
          read={page}
          waiting={t("diplomacy.list.reading")}
          failed={(error) => t("diplomacy.card.unreadable", { error })}
          className="browse-empty dip-unread"
          onRetry={retryPage("diplomacy", country)}
        />
      ) : (
        <div className="browse-cols no-tree">
          <div className="dip-side">
            <TiesStrip country={country} view={view} />
            <div className="dip-side-head">
              <Filters empires={empires} filter={filter} onFilter={setFilter} />
              <button type="button" onClick={showOnMap}>
                {t("diplomacy.map.show")}
              </button>
            </div>
            {shown.length === 0 && (
              <div className="muted">
                {t(empires.length === 0 ? "diplomacy.list.nobody" : "diplomacy.list.none")}
              </div>
            )}
            <div
              ref={grid}
              className="dip-grid"
              role="listbox"
              tabIndex={0}
              aria-label={t("diplomacy.list.label")}
              aria-activedescendant={active === null ? undefined : tileId(active.country)}
            >
              {groups.map(({ key, name, empires }) => (
                <div key={key} role="group" aria-label={t(name)} className="dip-group">
                  <div className="dip-group-name" aria-hidden="true">
                    <span>{t(name)}</span>
                    <span className="muted">{empires.length}</span>
                  </div>
                  <div className="dip-tiles">
                    {empires.map((each) => (
                      <EmpireTile
                        key={each.country}
                        id={tileId(each.country)}
                        empire={each}
                        active={each === active}
                        onPick={() => setPicked(each.country)}
                      />
                    ))}
                  </div>
                </div>
              ))}
            </div>
          </div>
          {active === null ? (
            <div className="browse-detail muted">{t("diplomacy.detail.pick")}</div>
          ) : (
            <BetweenTwo key={active.country} country={country} view={view} empire={active} />
          )}
        </div>
      )}
    </WindowFrame>
  );
}

/** The window on an empire's diplomacy, while it is open for one. */
export function DiplomacyWindow() {
  const country = useDiplomacyStore((s) => s.country);
  const other = useDiplomacyStore((s) => s.other);
  if (country === null) return null;
  return <Shown key={country} country={country} first={other} />;
}
