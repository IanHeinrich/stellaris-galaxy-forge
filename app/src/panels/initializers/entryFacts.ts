import { t } from "../../lib/i18n";
import type { BrowserEntry } from "../../lib/initializer/initializerBrowser";
import { planetsText, specialFacts } from "../addSystem/rowFacts";

/** What a row holds: its planets and belts, and the mod it comes from. */
export function entryFacts(entry: BrowserEntry): string[] {
  if (entry.kind === "cluster") return specialFacts(entry.special);
  const { planet_span, belts, mod_name } = entry.view;
  return [
    planetsText(planet_span),
    ...(belts > 0 ? [t("counts.belt", { n: belts })] : []),
    ...(mod_name === null ? [] : [mod_name]),
  ];
}
