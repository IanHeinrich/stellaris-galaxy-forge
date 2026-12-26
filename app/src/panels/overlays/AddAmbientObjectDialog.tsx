import { useMemo, useState } from "react";
import type { AmbientObjectView } from "../../generated/AmbientObjectView";
import {
  AMBIENT_OBJECTS_NEED_GAME_DATA,
  ambientObjectEntries,
  ambientObjectGroup,
  ambientObjectsUnread,
  inGameLines,
  matchingAmbientObjects,
  NO_AMBIENT_OBJECT_MATCHES,
  NO_AMBIENT_OBJECT_TYPES,
  namesakes,
  READING_AMBIENT_OBJECTS,
} from "../../lib/megastructures/ambientObjectAdd";
import { aboutMainStar, mainStarPoint } from "../../lib/megastructures/ambientObjects";
import { valueOf } from "../../lib/read";
import { whereText } from "../../lib/megastructures/megastructureCopy";
import {
  useAmbientObjectAddStore,
  type AmbientObjectAddPrompt,
} from "../../store/megastructures/ambientObjectAdd";
import { useSystemNames } from "../../store/browserRows";
import { hasGameData, useGameDataStore } from "../../store/gameDataStore";
import { useT, useTextMemo } from "../../store/app/languageStore";
import { requestRegistry, useRegistry } from "../../store/gameData/registryReads";
import { useSystemGeometry } from "../../store/galaxy/systemGeometry";
import { GameText } from "../GameText";
import { Icon } from "../parts";
import { ReadLine } from "../ReadLine";
import { PlaceDialog } from "./PlaceDialog";
import { PortraitList } from "./PortraitList";

/** The Add ambient object browser, while the system view's menu has asked for it. */
export function AddAmbientObjectDialog() {
  const prompt = useAmbientObjectAddStore((s) => s.prompt);
  return prompt === null ? null : <AddAmbientObjectForm prompt={prompt} />;
}

/**
 * The picked object: a larger picture, its name (with its key where another shares the name) and
 * description, what the game does with it and what places it.
 */
function AmbientObjectPreview({ view, keyed }: { view: AmbientObjectView; keyed: boolean }) {
  const t = useT();
  return (
    <aside className="megastructure-add-preview" aria-label={t("overlays.ambient.selected")}>
      {view.portrait === null ? (
        <span className="megastructure-add-picture ambient-object-placeholder" />
      ) : (
        <Icon className="megastructure-add-picture" keys={[view.portrait]} />
      )}
      <h2>{view.name}</h2>
      {keyed && <KeyLine view={view} />}
      {view.description !== null && (
        <p className="megastructure-add-description">
          <GameText text={view.description} />
        </p>
      )}
      <div className="megastructure-add-lines">
        <span className="muted">{t("overlays.ambient.in_game")}</span>
        <ul>
          {inGameLines(view).map((line) => (
            <li key={line}>{line}</li>
          ))}
        </ul>
      </div>
      {view.placed_by.length > 0 && (
        <div className="megastructure-add-lines">
          <span className="muted">{t("overlays.ambient.placed_by")}</span>
          <ul>
            {view.placed_by.map((key) => (
              <li key={key}>
                <code>{key}</code>
              </li>
            ))}
          </ul>
        </div>
      )}
    </aside>
  );
}

/** An object's key, which tells apart two objects of one name. */
function KeyLine({ view }: { view: AmbientObjectView }) {
  return (
    <span className="megastructure-add-summary muted">
      <code>{view.key}</code>
    </span>
  );
}

/**
 * Adds an ambient object where the system view's menu was opened: an object picked from the list,
 * searched by name, shown in the preview.
 */
function AddAmbientObjectForm({ prompt }: { prompt: AmbientObjectAddPrompt }) {
  const t = useT();
  const cancel = useAmbientObjectAddStore((s) => s.cancel);
  const add = useAmbientObjectAddStore((s) => s.add);
  const last = useAmbientObjectAddStore((s) => s.last);
  const ready = useGameDataStore(hasGameData);
  const read = useRegistry("ambientObjects");
  const views = valueOf(read);
  const { frame } = useSystemGeometry(prompt.system);
  const [systemName] = useSystemNames([prompt.system]);
  const entries = useMemo(() => (views === null ? [] : ambientObjectEntries(views)), [views]);
  const shared = useTextMemo(() => namesakes(entries), [entries]);
  const at = aboutMainStar(prompt, mainStarPoint(frame.layout, frame.details));
  const [picked, setPicked] = useState<string | null>(null);
  const [query, setQuery] = useState("");
  const visible = useMemo(() => matchingAmbientObjects(entries, query), [entries, query]);
  const opening = visible.find((v) => v.key === last) ?? visible[0] ?? null;
  const found = picked === null ? opening : (visible.find((v) => v.key === picked) ?? null);
  const shown = found?.key ?? null;
  // What the dialog opened on is a pick from then on: a reload that loses it picks no other.
  if (picked === null && shown !== null) setPicked(shown);

  const search = (typed: string) => {
    setQuery(typed);
    if (views === null) return;
    const matches = matchingAmbientObjects(entries, typed);
    if (!matches.some((v) => v.key === shown)) setPicked(matches[0]?.key ?? null);
  };
  const confirm = () => {
    if (found !== null) void add(found.key);
  };

  return (
    <PlaceDialog
      className="ambient-object-add-dialog"
      title={t("overlays.ambient.title", { system: systemName })}
      where={whereText({ kind: "space", ...at }, undefined)}
      addLabel={t("overlays.ambient.add")}
      addable={found !== null}
      onCancel={cancel}
      onConfirm={confirm}
    >
      {!ready ? (
        <div className="field">
          <span>{t("overlays.ambient.type")}</span>
          <output className="muted">{t(AMBIENT_OBJECTS_NEED_GAME_DATA)}</output>
        </div>
      ) : read.kind === "failed" ? (
        <div className="field">
          <span>{t("overlays.ambient.type")}</span>
          <ReadLine
            read={read}
            waiting=""
            failed={ambientObjectsUnread}
            onRetry={() => requestRegistry("ambientObjects")}
          />
        </div>
      ) : views !== null && entries.length === 0 ? (
        <div className="field">
          <span>{t("overlays.ambient.type")}</span>
          <output className="muted">{t(NO_AMBIENT_OBJECT_TYPES)}</output>
        </div>
      ) : (
        <div className="megastructure-add-browse ambient-object-add-browse">
          <PortraitList
            entries={visible}
            current={found}
            keyOf={(view) => view.key}
            heading={ambientObjectGroup}
            portrait={(view) => view.portrait}
            name={(view) => view.name}
            details={(view) => {
              const apart = shared.get(view.key);
              if (apart === undefined) return null;
              return (
                <>
                  {apart !== null && (
                    <span className="megastructure-add-summary muted">{apart}</span>
                  )}
                  <KeyLine view={view} />
                </>
              );
            }}
            filterLabel={t("overlays.ambient.filter")}
            listLabel={t("overlays.ambient.list")}
            noMatch={views === null ? null : t(NO_AMBIENT_OBJECT_MATCHES)}
            query={query}
            onQuery={search}
            onSelect={(view) => setPicked(view.key)}
            onConfirm={confirm}
          />
          {views === null ? (
            <div className="megastructure-add-loading" role="status" aria-busy="true">
              <span className="spinner" aria-hidden="true" />
              {t(READING_AMBIENT_OBJECTS)}
            </div>
          ) : found === null ? (
            <div className="muted">
              {t(
                visible.length === 0 ? NO_AMBIENT_OBJECT_MATCHES : "overlays.ambient.none_selected",
              )}
            </div>
          ) : (
            <AmbientObjectPreview view={found} keyed={shared.has(found.key)} />
          )}
        </div>
      )}
    </PlaceDialog>
  );
}
