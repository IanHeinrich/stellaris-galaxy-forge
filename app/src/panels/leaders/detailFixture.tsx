/** The chosen leader's side of the leaders window, for the tests of what it edits. */
import { valueOf } from "../../lib/read";
import { useCountryName } from "../../store/browserRows";
import { usePage } from "../../store/pages/usePage";
import { LeaderDetail } from "./LeaderDetail";

/** What the window shows beside the wall with leader `id` of `country` chosen. */
export function ChosenLeader({ country, id }: { country: number; id: number | null }) {
  const empire = useCountryName(country) ?? `#${country}`;
  const leader = valueOf(usePage("leaders", country))?.find((each) => each.id === id);
  return leader && <LeaderDetail leader={leader} country={country} empire={empire} />;
}
