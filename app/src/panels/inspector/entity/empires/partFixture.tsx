import type { ReactNode } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { countryPartEntry, type CountryPart } from "../../../../store/empires/countryParts";
import { useInspectorStore } from "../../../../store/inspectorStore";
import { drawnBy } from "../../../../test/drawn";
import { CountryPartView } from "./CountryPartView";

/** Opens `part` of country `country` over its page, as its card does, and draws it, with `beside` after it. */
export function drawPart(country: number, part: CountryPart, beside?: ReactNode): string {
  const entry = countryPartEntry(country, part);
  useInspectorStore.setState({
    stack: [{ ref: { kind: "country", id: country }, label: "Test Empire" }, entry],
    tab: "overview",
  });
  return drawnBy(() =>
    renderToStaticMarkup(
      <>
        <CountryPartView entry={entry} />
        {beside}
      </>,
    ),
  );
}
