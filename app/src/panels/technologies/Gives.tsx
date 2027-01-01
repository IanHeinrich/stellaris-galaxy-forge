import * as ipc from "../../api/ipc";
import type { UnlockView } from "../../generated/UnlockView";
import { UNLOCK_NAMES, type TechnologyRow } from "../../lib/technologies/technologies";
import { wikiPage } from "../../lib/technologies/wiki";
import { useT } from "../../store/app/languageStore";
import { reportFailure } from "../../store/fileSessionStore";
import { GiftIcon } from "./GiftIcon";
import { GiftRow } from "./GiftRow";

/** How much of what a technology gives is named before the rest is counted. */
const NAMED = 8;

/** Something a technology unlocks, a ship part with a link to its page on the wiki. */
function Unlock({ unlock }: { unlock: UnlockView }) {
  const t = useT();
  const { name, kind, part } = unlock;
  const look = t("technologies.detail.wiki_label", { name });
  return (
    <GiftRow item={unlock} kind={kind === null ? undefined : t(UNLOCK_NAMES[kind])}>
      {part === null ? undefined : (
        <button
          type="button"
          className="link in-text tech-wiki"
          aria-label={look}
          title={look}
          onClick={() => reportFailure(ipc.openUrl(wikiPage(part, name)))}
        >
          {t("technologies.detail.wiki")}
        </button>
      )}
    </GiftRow>
  );
}

/** What a technology unlocks, and how much of what it improves. */
export function Gives({ def }: Pick<TechnologyRow, "def">) {
  const t = useT();
  const { unlocks, effects } = def;
  const rest = [...unlocks, ...effects].slice(NAMED);
  if (unlocks.length + effects.length === 0) return null;
  return (
    <>
      <div className="tech-heading">{t("technologies.detail.gives")}</div>
      {unlocks.slice(0, NAMED).map((unlock) => (
        <Unlock key={unlock.name} unlock={unlock} />
      ))}
      {effects.slice(0, Math.max(0, NAMED - unlocks.length)).map(({ name, amount, icon }) => (
        <div key={`${name}:${amount}`} className="tech-fact tech-given">
          <GiftIcon icon={icon} bonus />
          <span>{name}</span>
          <span>{amount}</span>
        </div>
      ))}
      {rest.length > 0 && (
        <div className="muted" title={rest.map(({ name }) => name).join("\n")}>
          {t("technologies.detail.more", { count: String(rest.length) })}
        </div>
      )}
    </>
  );
}
