import { useMemo, useState } from "react";
import { everyRelic, heldRelics, matchingRelics, type RelicTile } from "../../lib/empires/relics";
import { entityName } from "../../lib/names";
import { valueOf } from "../../lib/read";
import { useT, useTextMemo } from "../../store/app/languageStore";
import { useCountryName } from "../../store/browserRows";
import { useRelicsStore } from "../../store/empires/relicsStore";
import { useGalaxyStore } from "../../store/galaxyStore";
import { hasGameData, useGameDataStore } from "../../store/gameDataStore";
import { retryPage, usePage } from "../../store/pages/usePage";
import { EditFoot } from "../browseDialog/EditFoot";
import { WallDialog } from "../browseDialog/WallDialog";
import { Icon } from "../parts";
import { ReadLine } from "../ReadLine";
import { RelicDetail } from "./RelicDetail";
import "./relics.css";

/** A relic by its picture and name, and who else has it where one is to be added. */
function Tile({ relic, adding }: { relic: RelicTile; adding: boolean }) {
  const t = useT();
  const { label, def, held, holders } = relic;
  return (
    <>
      <Icon className="relic-art" keys={def?.icon == null ? [] : [def.icon]} lazy />
      <span>{label}</span>
      {adding && held && <span className="muted">{t("entity.relic_picker.has_it")}</span>}
      {adding && !held && holders.length === 1 && <span className="muted">{holders[0].name}</span>}
      {adding && !held && holders.length > 1 && (
        <span className="muted">{t("counts.empire", { n: holders.length })}</span>
      )}
    </>
  );
}

/** The window on the relics of `country`: those it has, or every one while one is to be added. */
function Shown({ country }: { country: number }) {
  const t = useT();
  const close = useRelicsStore((s) => s.close);
  const defs = useGameDataStore((s) => s.relics);
  const hasData = useGameDataStore(hasGameData);
  const countries = useGalaxyStore((s) => s.countries);
  const name = useCountryName(country) ?? `#${country}`;
  const read = usePage("relics", country);
  const view = valueOf(read) ?? null;

  const [adding, setAdding] = useState(false);
  const [query, setQuery] = useState("");
  const [picked, setPicked] = useState<string | null>(null);

  const relics = useTextMemo(() => {
    if (view === null) return [];
    const empire = (id: number) => {
      const node = countries.get(id);
      return node === undefined ? `#${id}` : entityName("country", node);
    };
    return adding ? everyRelic(view, defs, empire) : heldRelics(view, defs, empire);
  }, [view, defs, countries, adding]);
  const shown = useMemo(() => matchingRelics(relics, query), [relics, query]);
  const byKey = useMemo(() => new Map(shown.map((relic) => [relic.key, relic])), [shown]);
  const chosen = (picked === null ? undefined : byKey.get(picked)) ?? shown[0];

  const show = (every: boolean) => {
    setAdding(every);
    setQuery("");
  };
  const none =
    view === null ? (
      <ReadLine
        read={read}
        waiting={t("entity.relic_picker.reading")}
        failed={(error) => t("entity.relics.unreadable", { error })}
        onRetry={retryPage("relics", country)}
      />
    ) : (
      relics.length > 0 && t("entity.relic_picker.none_match")
    );
  return (
    <WallDialog
      title={t(adding ? "entity.relic_picker.window" : "entity.relics.window", { empire: name })}
      className="relics"
      onClose={close}
      onEscape={adding ? () => show(false) : undefined}
      searchLabel={t(
        adding ? "entity.relic_picker.placeholder" : "entity.relic_picker.search_name",
      )}
      query={query}
      onQuery={setQuery}
      heading={
        adding ? (
          <>
            <button
              type="button"
              title={t("inspector.crumbs.back")}
              aria-label={t("inspector.crumbs.back")}
              onClick={() => show(false)}
            >
              ‹
            </button>
            <h2>{t("entity.relic_picker.name")}</h2>
          </>
        ) : (
          <>
            <h2>{t("entity.relics.count", { n: relics.length })}</h2>
            <button
              type="button"
              className="wall-gold"
              disabled={!hasData || view === null}
              title={t(
                hasData
                  ? "entity.relic_picker.opener_title"
                  : "entity.relic_picker.opener_needs_game_data",
              )}
              onClick={() => show(true)}
            >
              {t("entity.relic_picker.opener_label")}
            </button>
          </>
        )
      }
      label={t(adding ? "entity.relic_picker.name" : "entity.relics.title")}
      keys={shown.map(({ key }) => key)}
      tile={(key) => {
        const relic = byKey.get(key);
        return relic && <Tile relic={relic} adding={adding} />;
      }}
      chosen={chosen?.key ?? null}
      onChoose={setPicked}
      none={none}
      detail={
        view === null || chosen === undefined ? undefined : (
          <RelicDetail
            key={`${adding}:${chosen.key}`}
            country={country}
            empire={name}
            relic={chosen}
            view={view}
            adding={adding}
          />
        )
      }
      foot={<EditFoot onDone={close} />}
    />
  );
}

/** An empire's relics, over the map. */
export function RelicsWindow() {
  const country = useRelicsStore((s) => s.country);
  return country === null ? null : <Shown key={country} country={country} />;
}
