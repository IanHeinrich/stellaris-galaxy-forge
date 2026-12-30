import { defaultBeltKind } from "../../../lib/details/orbitIntent";
import { BELT_DOTS } from "../../../lib/visual/beltDots";
import { useSystemGeometry } from "../../../store/galaxy/systemGeometry";
import { useGameDataStore } from "../../../store/gameDataStore";
import { MenuItem } from "./MenuItem";
import { Submenu } from "./Submenu";

/** The belt kinds the game data has, each with a dot of its colour, for `pick`. */
export function BeltKindItems({ pick }: { pick: (kind: string) => unknown }) {
  const kinds = useGameDataStore((s) => s.summary?.belt_kinds);
  return kinds?.map(({ key, name, look }) => (
    <MenuItem key={key} run={() => pick(key)}>
      <span className="belt-kind">
        <span className="belt-dot" style={{ background: BELT_DOTS[look] }} aria-hidden="true" />
        {name}
      </span>
    </MenuItem>
  ));
}

/** Asks for the kind of a new belt; without game data it takes the kind of `system`'s first belt. */
export function BeltItem({
  system,
  label,
  refusal = null,
  pick,
}: {
  system: number;
  label: string;
  refusal?: string | null;
  pick: (kind: string) => unknown;
}) {
  const asks = useGameDataStore((s) => (s.summary?.belt_kinds.length ?? 0) > 0);
  const { frame } = useSystemGeometry(system);
  if (!asks || refusal !== null) {
    return (
      <MenuItem refusal={refusal} run={() => pick(defaultBeltKind(frame.details))}>
        {label}
      </MenuItem>
    );
  }
  return (
    <Submenu label={label}>
      <BeltKindItems pick={pick} />
    </Submenu>
  );
}
