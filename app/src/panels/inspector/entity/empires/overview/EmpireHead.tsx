import type { CSSProperties } from "react";
import type { CountryNode } from "../../../../../generated/CountryNode";
import { empireFlagKey } from "../../../../../lib/details/fleets";
import { governmentLabel } from "../../../../../lib/empires/government";
import { entityName } from "../../../../../lib/names";
import { valueOf } from "../../../../../lib/read";
import { useT } from "../../../../../store/app/languageStore";
import { useGameDataStore } from "../../../../../store/gameDataStore";
import { usePage } from "../../../../../store/pages/usePage";
import { Icon } from "../../../../parts";
import { useOwnerCss } from "../../../ownerCss";
import { PageHead } from "../../../PageHead";
import { Dotted } from "../../../parts";
import { EditLook } from "../EmpireLook";

/** How many systems an empire has, and its authority. */
function Facts({ country }: { country: CountryNode }) {
  const t = useT();
  const authority = valueOf(usePage("government", country.id))?.held.authority ?? null;
  const def = useGameDataStore((s) =>
    authority === null ? undefined : s.authorities.get(authority),
  );
  const systems = t("counts.system", { n: country.system_count });
  return (
    <Dotted
      parts={authority === null ? [systems] : [systems, def?.name ?? governmentLabel(authority)]}
    />
  );
}

/** What heads an empire's page: its flag, name and ruler on its map colour. */
export function EmpireHead({ country }: { country: CountryNode }) {
  const color = useOwnerCss(country.id) ?? undefined;
  const flag = empireFlagKey(country);
  const ruler = valueOf(usePage("leaders", country.id))?.find((each) => each.ruler);
  return (
    <div
      className={ruler?.face ? "empire-head ruled" : "empire-head"}
      style={{ "--empire": color } as CSSProperties}
    >
      {ruler?.face && <Icon className="empire-head-ruler" keys={[ruler.face.key]} />}
      <PageHead
        picture={{
          art: (
            <Icon
              className="ins-flag"
              keys={flag === null ? [] : [flag]}
              style={{ background: color }}
            />
          ),
          foot: <EditLook country={country.id} />,
        }}
        name={entityName("country", country)}
        sub={<Facts country={country} />}
      />
    </div>
  );
}
