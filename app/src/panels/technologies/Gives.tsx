import * as ipc from "../../api/ipc";
import type { UnlockView } from "../../generated/UnlockView";
import { UNLOCK_NAMES, type TechnologyRow } from "../../lib/technologies/technologies";
import { wikiPage } from "../../lib/technologies/wiki";
import { useT } from "../../store/app/languageStore";
import { reportFailure } from "../../store/fileSessionStore";
import { HoverCard } from "../inspector/HoverCard";
import { HoverRow } from "../inspector/HoverRow";
import { GiftIcon } from "./GiftIcon";

/** How much of what a technology gives is named before the rest is counted. */
const NAMED = 8;

/** Something a technology unlocks: its card has its picture and what the game says of it. */
function Unlock({ unlock }: { unlock: UnlockView }) {
  const t = useT();
  const { name, icon, description, part } = unlock;
  const kind = unlock.kind === null ? undefined : t(UNLOCK_NAMES[unlock.kind]);
  const told = icon !== null || description !== null;
  const look = t("technologies.detail.wiki_label", { name });
  return (
    <HoverRow
      className="tech-fact tech-given"
      label={told ? name : undefined}
      focusable={told && part === null}
      card={
        told
          ? (cardId, rowId) => (
              <HoverCard
                id={cardId}
                rowId={rowId}
                beside=".browse-detail"
                lead={<GiftIcon icon={icon} large />}
                item={{
                  label: name,
                  category: kind,
                  effects: [],
                  ...(description !== null && { description }),
                }}
              />
            )
          : null
      }
    >
      {() => (
        <>
          <GiftIcon icon={icon} />
          <span>{name}</span>
          <span className="muted">
            {kind}
            {part !== null && (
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
          </span>
        </>
      )}
    </HoverRow>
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
