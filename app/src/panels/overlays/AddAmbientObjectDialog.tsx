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
import { BrowseDialog } from "../browseDialog/BrowseDialog";
import { useHeadingTree } from "../browseDialog/useHeadingTree";
import { WindowFoot } from "../browseDialog/WindowFoot";
import { AddRow, WhereField } from "./AddParts";
import "../panels.css";
import "./addWindows.css";

/** The Add ambient object window, while it has been asked for. */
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
    <>
      {view.portrait === null ? (
        <span className="add-picture ambient-object-placeholder" />
      ) : (
        <Icon className="add-picture" keys={[view.portrait]} />
      )}
      <h2>{view.name}</h2>
      {keyed && <KeyLine view={view} />}
      {view.description !== null && (
        <p className="add-description">
          <GameText text={view.description} />
        </p>
      )}
      <div className="add-lines">
        <span className="muted">{t("overlays.ambient.in_game")}</span>
        <ul>
          {inGameLines(view).map((line) => (
            <li key={line}>{line}</li>
          ))}
        </ul>
      </div>
      {view.placed_by.length > 0 && (
        <div className="add-lines">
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
    </>
  );
}

/** An object's key, which tells apart two objects of one name. */
function KeyLine({ view }: { view: AmbientObjectView }) {
  return (
    <span className="add-summary muted">
      <code>{view.key}</code>
    </span>
  );
}

const NO_VIEWS: ReadonlyMap<string, AmbientObjectView> = new Map();

/**
 * Adds an ambient object where the system view's menu was opened, or from the system's page where
 * a click on the map then says: an object picked from the list,
 * searched by name, shown beside it. While the objects are read again the old list stays, and
 * nothing is added from it, as an object it lists may be gone.
 */
function AddAmbientObjectForm({ prompt }: { prompt: AmbientObjectAddPrompt }) {
  const t = useT();
  const cancel = useAmbientObjectAddStore((s) => s.cancel);
  const add = useAmbientObjectAddStore((s) => s.add);
  const last = useAmbientObjectAddStore((s) => s.last);
  const ready = useGameDataStore(hasGameData);
  const read = useRegistry("ambientObjects");
  const held = useGameDataStore((s) => s.heldLists.ambientObjects);
  const views = valueOf(read.kind === "waiting" ? (held ?? read) : read);
  const { frame } = useSystemGeometry(prompt.system);
  const [systemName] = useSystemNames([prompt.system]);
  const entries = useMemo(() => ambientObjectEntries(views ?? NO_VIEWS), [views]);
  const shared = useTextMemo(() => namesakes(entries), [entries]);
  const at = prompt.at && aboutMainStar(prompt.at, mainStarPoint(frame.layout, frame.details));
  const [picked, setPicked] = useState<string | null>(null);
  const [query, setQuery] = useState("");
  const { tree, inGroup } = useHeadingTree(
    t("overlays.ambient.groups"),
    entries,
    ambientObjectGroup,
  );
  const visible = matchingAmbientObjects(entries, query).filter(inGroup);
  const byKey = new Map(visible.map((view) => [view.key, view]));
  const opening = (last === null ? undefined : byKey.get(last)) ?? visible[0] ?? null;
  const found = picked === null ? opening : (byKey.get(picked) ?? null);
  const shown = found?.key ?? null;
  // What the window opened on is a pick from then on: a reload that loses it picks no other.
  if (picked === null && shown !== null) setPicked(shown);

  const addable = found !== null && read.kind === "ready";
  const confirm = () => {
    if (addable) void add(found.key);
  };
  const unread = !ready ? (
    <span className="muted">{t(AMBIENT_OBJECTS_NEED_GAME_DATA)}</span>
  ) : views === null ? (
    <ReadLine
      read={read}
      waiting={t(READING_AMBIENT_OBJECTS)}
      failed={ambientObjectsUnread}
      onRetry={() => requestRegistry("ambientObjects")}
    />
  ) : (
    entries.length === 0 && <span className="muted">{t(NO_AMBIENT_OBJECT_TYPES)}</span>
  );

  return (
    <BrowseDialog
      title={t("overlays.ambient.title", { system: systemName })}
      onClose={cancel}
      searchLabel={t("overlays.ambient.filter")}
      query={query}
      onQuery={setQuery}
      tree={tree}
      keys={[...byKey.keys()]}
      rows={{
        label: t("overlays.ambient.list"),
        idPrefix: "ambient-row-",
        rowClassName: "add-row",
        heading: (key) => ambientObjectGroup(byKey.get(key)!),
        none: t(NO_AMBIENT_OBJECT_MATCHES),
        renderRow: (key) => {
          const view = byKey.get(key)!;
          const apart = shared.get(key);
          return (
            <AddRow portrait={view.portrait} name={view.name}>
              {typeof apart === "string" && <span className="add-summary muted">{apart}</span>}
              {apart !== undefined && <KeyLine view={view} />}
            </AddRow>
          );
        },
      }}
      unread={unread}
      highlighted={shown}
      onHighlight={setPicked}
      onChoose={confirm}
      detail={
        <aside className="browse-detail add-detail" aria-label={t("overlays.ambient.selected")}>
          {found !== null ? (
            <AmbientObjectPreview view={found} keyed={shared.has(found.key)} />
          ) : (
            !unread && <div className="muted">{t("overlays.ambient.none_selected")}</div>
          )}
          {at && <WhereField where={whereText({ kind: "space", ...at }, undefined)} />}
        </aside>
      }
      foot={
        <WindowFoot
          action={at ? t("overlays.ambient.add") : t("browser.kind.place")}
          disabled={!addable}
          onCancel={cancel}
          onAct={confirm}
        />
      }
    />
  );
}
