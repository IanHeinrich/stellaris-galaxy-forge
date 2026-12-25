import type { CountryNode } from "../../generated/CountryNode";
import type { Flag } from "../../generated/Flag";
import type { EmpireGovernment } from "../../generated/EmpireGovernment";
import type { GovernmentView } from "../../generated/GovernmentView";
import { name } from "./common";

/** Flags named `names`, each set on day one, as a save's projections list them. */
export function dayOneFlags(...names: string[]): Flag[] {
  return names.map((name) => ({ name, value: { kind: "plain", date: 62808000 } }));
}

/** The one `CountryNode` builder: an empire of a 4.4 save, with no map colours. */
export function countryNode(over: Partial<CountryNode> = {}): CountryNode {
  return {
    id: 7,
    name: name("NAME_Test_Empire"),
    name_key: "NAME_Test_Empire",
    country_type: "default",
    capital_system: 1,
    colony_count: 0,
    system_count: 2,
    colors: ["fixture_blue", "fixture_blue"],
    border_color: null,
    fill_color: null,
    use_map_color: false,
    painted_border: "fixture_blue",
    painted_fill: "fixture_blue",
    has_map_colors: false,
    flag_icon: null,
    flag_background: null,
    flags: [],
    ...over,
  };
}

/** An empire's government: a democracy of two ethics, no civic judged. */
export function governmentView(over: Partial<EmpireGovernment> = {}): GovernmentView {
  return {
    held: {
      authority: "auth_democratic",
      ethics: ["ethic_militarist", "ethic_xenophile"],
      gestalt: false,
      civics: [],
      origin: "origin_default",
      seats: [],
      country_type: "default",
      nomadic: false,
      graphical_culture: null,
      founder: null,
      ...over,
    },
    kind: null,
    ethic_points: 3,
    civics: [],
  };
}
