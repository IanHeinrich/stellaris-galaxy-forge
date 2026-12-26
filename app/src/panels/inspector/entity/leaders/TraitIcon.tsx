import type { LeaderTraitView } from "../../../../generated/LeaderTraitView";
import { Icon } from "../../../parts";

/** A trait's icon; a `lazy` one is asked for once it scrolls into view. */
export function TraitIcon({ view, lazy }: { view: Pick<LeaderTraitView, "icon">; lazy?: boolean }) {
  return <Icon keys={view.icon === null ? [] : [view.icon]} lazy={lazy} />;
}
