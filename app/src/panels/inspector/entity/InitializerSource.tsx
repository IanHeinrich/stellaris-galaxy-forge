import type { BodySpawn } from "../../../generated/BodySpawn";
import type { InitializerDefinition } from "../../../generated/InitializerDefinition";
import type { SourceLine } from "../../../generated/SourceLine";
import { fileName, normalise } from "../../../lib/paths";
import { useGalaxyStore } from "../../../store/galaxyStore";
import { useT } from "../../../store/app/languageStore";
import { ScriptSnippet, type LineLink, type SnippetMark } from "../../ScriptSnippet";
import { retryPage, useInitializerDefinition } from "../../../store/pages/usePage";
import { ReadLine } from "../../ReadLine";

/** The lines of `definition` the block written at `at` spans; none for one written in another file. */
function blockMark(definition: InitializerDefinition, at: SourceLine): SnippetMark | undefined {
  if (normalise(at.file) !== normalise(definition.at.file)) return undefined;
  const lines = definition.text.split("\n").length;
  const first = at.line - definition.at.line + 1;
  if (first < 1 || first > lines) return undefined;
  return { first, last: Math.min((at.last ?? at.line) - definition.at.line + 1, lines) };
}

/**
 * The lines of `definition` that place `spawn`'s body: its block, or, for a body an inline script
 * places, the first `inline_script` line that calls that script.
 */
function spawnMark(
  definition: InitializerDefinition,
  spawn: BodyBlock | undefined,
): SnippetMark | undefined {
  if (spawn?.at === undefined) return undefined;
  const block = blockMark(definition, spawn.at);
  if (block !== undefined || spawn.from_script === null) return block;
  const call = definition.inline_scripts.find((c) => c.script === spawn.from_script);
  return call === undefined ? undefined : { first: call.line, last: call.line };
}

function scriptLinks(definition: InitializerDefinition): LineLink[] {
  return definition.inline_scripts.flatMap((call) =>
    call.file === undefined ? [] : [{ line: call.line, target: call.file, name: call.script }],
  );
}

/** Where a body's block is written, and the inline script it was read from. */
type BodyBlock = Pick<BodySpawn, "at" | "from_script">;

/**
 * System `system`'s initializer as the game data defines it, under a heading with its name and
 * file, each `inline_script` line with a button to its script. With `spawn`, the lines that place
 * that body are marked. Nothing for a system with no initializer or without game data.
 */
export function InitializerSource({ system, spawn }: { system: number; spawn?: BodyBlock }) {
  const name = useGalaxyStore((s) => s.systems.get(system)?.initializer ?? "");
  const read = useInitializerDefinition(name);
  const t = useT();
  if (read === null) return null;
  if (read.kind !== "ready") {
    return (
      <ReadLine
        read={read}
        waiting={t("entity.initializer_source.reading", { name })}
        failed={(error) => t("entity.initializer_source.unreadable", { name, error })}
        className="muted ins-hint"
        onRetry={retryPage("definition", name)}
      />
    );
  }
  const definition = read.value;
  return (
    <div className="ins-init-source">
      <div className="ins-init-head">
        <span className="mono ins-init-name">{name}</span>
        <span className="muted ins-init-file" title={definition.at.file}>
          {fileName(definition.at.file)}
        </span>
      </div>
      <ScriptSnippet
        text={definition.text}
        source={definition.at}
        folded={false}
        mark={spawnMark(definition, spawn)}
        lineLinks={scriptLinks(definition)}
      />
    </div>
  );
}
