import type { EntityAddr } from "../../../generated/EntityAddr";
import { ENTITY_MESSAGES } from "../../../lib/entityMessages";
import { valueOf } from "../../../lib/read";
import { useFileSessionStore } from "../../../store/fileSessionStore";
import { useT } from "../../../store/app/languageStore";
import { retryPage, usePage } from "../../../store/pages/usePage";
import { ReadLine } from "../../ReadLine";
import { ScriptSnippet } from "../../ScriptSnippet";
import { InitializerSource } from "./InitializerSource";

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
  const page = usePage("source", addr);
  const source = valueOf(page);
  const path = useFileSessionStore((s) => s.path);
  const t = useT();
  if (source === null) {
    return (
      <ReadLine
        read={page}
        waiting={t(ENTITY_MESSAGES.textReading[addr.kind])}
        failed={(error) => t(ENTITY_MESSAGES.textUnreadable[addr.kind], { error })}
        className="muted ins-empty"
        onRetry={retryPage("source", addr)}
      />
    );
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
