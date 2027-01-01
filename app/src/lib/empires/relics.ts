import type { RelicsView } from "../../generated/RelicsView";
import type { RelicView } from "../../generated/RelicView";
import { byLabel, searchText, type PickerSection, type PickRow } from "../details/picker";
import { t } from "../i18n";
import { keyWords } from "../text";

type Definitions = ReadonlyMap<string, RelicView>;

/** What a relic is called where the game data lacks it: its key made readable. */
export function relicLabel(key: string): string {
  return keyWords(key.replace(/^r_/, ""));
}

/** What having `relic` does for the empire of `view`, a line each. */
export function relicEffects(view: RelicsView, relic: string): string[] {
  return view.effects.find((each) => each.relic === relic)?.lines ?? [];
}

/** A relic the picker offers: a new one, or the one another empire has. */
export interface RelicPickRow extends PickRow {
  def: RelicView;
  effects: string[];
  /** The empire it would come from; `null` for a new one. */
  from: { country: number; name: string } | null;
  /** The empire has one. */
  held: boolean;
}

/**
 * The relics other empires have and this one lacks, a row for each empire that has it, then every
 * relic of the game data, both by name.
 */
export function relicPickRows(
  view: RelicsView,
  defs: Definitions,
  empireName: (country: number) => string,
): RelicPickRow[] {
  const row = (def: RelicView, from: RelicPickRow["from"]): RelicPickRow => ({
    def,
    from,
    effects: relicEffects(view, def.key),
    held: view.held.includes(def.key),
    label: def.name,
    usual: def.source === null,
    search: searchText([def.name, def.key, def.source ?? "", from?.name ?? ""]),
  });
  const elsewhere = view.elsewhere.flatMap(({ country, relics }) =>
    relics
      .filter((relic) => !view.held.includes(relic))
      .flatMap((relic) => defs.get(relic) ?? [])
      .map((def) => row(def, { country, name: empireName(country) })),
  );
  return [...byLabel(elsewhere), ...byLabel([...defs.values()].map((def) => row(def, null)))];
}

/** The rows `query` leaves: those of other empires first. */
export function relicPickSections(
  rows: readonly RelicPickRow[],
  query: string,
): PickerSection<RelicPickRow>[] {
  const words = searchText(query.trim());
  const matching = rows.filter((row) => row.search.includes(words));
  return [
    {
      title: t("entity.relic_picker.elsewhere"),
      rows: matching.filter((row) => row.from !== null),
    },
    { title: t("entity.relic_picker.new"), rows: matching.filter((row) => row.from === null) },
  ].filter((section) => section.rows.length > 0);
}
