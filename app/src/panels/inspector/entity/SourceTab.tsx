import type { EntityAddr } from "../../../generated/EntityAddr";
import { ENTITY_MESSAGES } from "../../../lib/entityMessages";
import { useFileSessionStore } from "../../../store/fileSessionStore";
import { useT } from "../../../store/languageStore";
import { ScriptSnippet } from "../../ScriptSnippet";
import { Empty } from "../parts";
import { InitializerSource } from "./InitializerSource";
import { useEntitySource } from "./useEntity";

/** The entity's own text, then, where `system` is given, that system's initializer. */
export function SourceTab({ addr, system }: { addr: EntityAddr; system?: number }) {
  return (
    <>
      <OwnText addr={addr} />
      {system !== undefined && <InitializerSource system={system} />}
    </>
  );
}

/**
 * The entity's current bytes, read-only, laid out one statement per line for reading, with the
 * text an op changed marked. A scenario writes a whole system as one line; the file keeps it so.
 * A scenario's text has the Open button for its line in the file.
 */
function OwnText({ addr }: { addr: EntityAddr }) {
  const { value: source, error } = useEntitySource(addr);
  const path = useFileSessionStore((s) => s.path);
  const t = useT();
  if (error !== undefined) {
    return <Empty>{t(ENTITY_MESSAGES.textUnreadable[addr.kind], { error })}</Empty>;
  }
  if (source === undefined) {
    return <Empty>{t(ENTITY_MESSAGES.textReading[addr.kind])}</Empty>;
  }
  return (
    <>
      <ScriptSnippet
        text={source.text}
        changed={source.changed}
        layout
        source={
          path === null || source.line === undefined ? undefined : { file: path, line: source.line }
        }
      />
      {source.truncated && (
        <div className="muted ins-hint">{t(ENTITY_MESSAGES.textTruncated[addr.kind])}</div>
      )}
    </>
  );
}
