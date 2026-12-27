import { useEffect, useMemo } from "react";
import { bodyGroups, bodyRows, RANDOM_ROW } from "../../../lib/addBodyRows";
import { valueOf } from "../../../lib/read";
import { useT } from "../../../store/app/languageStore";
import { useSystemNames } from "../../../store/browserRows";
import { useDetailsStore } from "../../../store/detailsStore";
import { useGalaxyStore } from "../../../store/galaxyStore";
import { requestRegistry, useRegistry } from "../../../store/gameData/registryReads";
import { useGameDataStore } from "../../../store/gameDataStore";
import { useAddBodyStore } from "../../../store/pickers/addBodyStore";
import { BrowseDialog } from "../../browseDialog/BrowseDialog";
import { WindowFoot } from "../../browseDialog/WindowFoot";
import { ReadLine } from "../../ReadLine";
import { useSystemBodyNamer } from "../../useBodyName";
import { AddBodyDetail } from "./AddBodyDetail";
import { AddBodyRow } from "./AddBodyRow";
import { LookPage } from "./LookPage";
import "../../panels.css";
import "../builders/builders.css";
import "./add.css";

/** Where the body goes, in words. */
function Where({ system }: { system: number }) {
  const t = useT();
  const around = useAddBodyStore((s) => s.around);
  const { radius } = useAddBodyStore((s) => s.at);
  const [name] = useSystemNames([system]);
  const nameOf = useSystemBodyNamer(system);
  return around === null
    ? t("edits.add_body.orbit_note", { radius: String(Math.round(radius)), name })
    : t("edits.add_body.moon_note", { name: nameOf(around) ?? `#${around}` });
}

function Browsing({ system }: { system: number }) {
  const t = useT();
  const close = useAddBodyStore((s) => s.close);
  const query = useAddBodyStore((s) => s.query);
  const setQuery = useAddBodyStore((s) => s.setQuery);
  const group = useAddBodyStore((s) => s.group);
  const setGroup = useAddBodyStore((s) => s.setGroup);
  const highlighted = useAddBodyStore((s) => s.highlighted);
  const highlight = useAddBodyStore((s) => s.highlight);
  const recent = useAddBodyStore((s) => s.recent);
  const moon = useAddBodyStore((s) => s.around !== null);
  const failed = useAddBodyStore((s) => s.failed);
  const draft = useAddBodyStore((s) => s.draft);
  const shuffle = useAddBodyStore((s) => s.shuffle);
  const place = useAddBodyStore((s) => s.place);
  const noteSystem = useAddBodyStore((s) => s.noteSystem);
  const planetClasses = useGameDataStore((s) => s.planetClasses);
  const details = useDetailsStore((s) => s.details.get(system));
  const here = useGalaxyStore((s) => s.systems.has(system));
  useEffect(noteSystem, [noteSystem, details, here]);

  const registry = moon ? "addedMoonClasses" : "addedPlanetClasses";
  const read = useRegistry(registry);
  const picks = useMemo(() => valueOf(read) ?? [], [read]);
  const groups = useMemo(
    () => bodyGroups(picks, planetClasses, recent),
    [picks, planetClasses, recent],
  );
  const keys = useMemo(() => bodyRows(picks, groups, group, query), [picks, groups, group, query]);
  const byKey = useMemo(() => new Map(picks.map((pick) => [pick.key, pick])), [picks]);
  const lit = read.kind === "ready" && keys.includes(highlighted) ? highlighted : null;
  const canPlace = lit !== null && failed === null;
  const add = () => {
    if (canPlace) void place();
  };

  return (
    <>
      <BrowseDialog
        title={t(moon ? "edits.add_body.moon_title" : "edits.add_body.planet_title")}
        className="ab"
        onClose={close}
        searchLabel={t("edits.add_body.search")}
        query={query}
        onQuery={setQuery}
        tree={{
          label: t("edits.add_body.groups"),
          groups: groups.map(({ id, label, picks: held }) => ({ id, label, count: held.length })),
          total: read.kind === "ready" ? picks.length : null,
          selected: group,
          onSelect: setGroup,
        }}
        keys={keys}
        rows={{
          label: t("edits.add_body.list"),
          idPrefix: "ab-row-",
          rowClassName: "ab-row",
          none: t("edits.add_body.nothing_found"),
          renderRow: (key) => {
            const pick = byKey.get(key);
            if (pick !== undefined) return <AddBodyRow pick={pick} />;
            return key === RANDOM_ROW ? <AddBodyRow pick={null} /> : null;
          },
        }}
        unread={
          read.kind !== "ready" && (
            <ReadLine
              read={read}
              waiting={t("overlays.menu.reading_classes")}
              onRetry={() => requestRegistry(registry)}
            />
          )
        }
        highlighted={lit}
        onHighlight={highlight}
        onChoose={(_keepOpen, repeat) => {
          if (!repeat) add();
        }}
        detail={
          lit === null ? (
            <div className="browse-detail muted">
              {t("fields.special_picker.nothing_highlighted")}
            </div>
          ) : (
            <AddBodyDetail system={system} pick={byKey.get(lit) ?? null} refused={failed} />
          )
        }
        foot={
          <WindowFoot
            note={lit !== null && <Where system={system} />}
            action={t("fields.special_picker.place")}
            disabled={!canPlace}
            blocked={failed}
            onCancel={close}
            onAct={add}
          >
            {lit !== null && (
              <button type="button" onClick={shuffle}>
                {t("fields.special_picker.shuffle")}
              </button>
            )}
          </WindowFoot>
        }
      />
      {draft !== null && <LookPage planetClass={highlighted} chosen={draft} />}
    </>
  );
}

/**
 * The "Add a planet" and "Add a moon" window: every class a new body can be, the highlighted one
 * shown as it would be placed in the system.
 */
export function AddBodyWindow() {
  const system = useAddBodyStore((s) => s.system);
  return system === null ? null : <Browsing system={system} />;
}
