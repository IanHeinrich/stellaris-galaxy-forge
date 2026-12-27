import { applyOp } from "../../store/editor/editorEdits";
import { useEditorStore } from "../../store/editorStore";
import { useSystemNames } from "../../store/browserRows";
import { useGalaxyStore } from "../../store/galaxyStore";
import { useT } from "../../store/app/languageStore";
import { deleteSelection } from "../../store/editor/removalEdits";
import { Chip } from "../parts";
import { PageHead } from "./PageHead";
import { Empty, Properties, PropertyRow } from "./parts";

/** One hyperlane: its length against the distance it spans, and the two edits it allows. */
export function LaneView({ a, b }: { a: number; b: number }) {
  const select = useEditorStore((s) => s.select);
  const systems = useGalaxyStore((s) => s.systems);
  const [nameA, nameB] = useSystemNames([a, b]);
  const t = useT();

  const systemA = systems.get(a);
  const systemB = systems.get(b);
  if (!systemA || !systemB) {
    return <Empty>{t("inspector.lane.loading", { a: String(a), b: String(b) })}</Empty>;
  }

  const lane = systemA.lanes.find((l) => l.to === b);
  const length = lane?.length ?? null;
  const distance = Math.hypot(systemB.x - systemA.x, systemB.y - systemA.y);
  const mismatch = lane?.stale ?? false;
  return (
    <>
      <PageHead
        name={
          <>
            <button
              className="link"
              onClick={() => void select(a)}
              title={t("inspector.lane.jump_to", { id: String(a) })}
            >
              {nameA}
            </button>
            {" — "}
            <button
              className="link"
              onClick={() => void select(b)}
              title={t("inspector.lane.jump_to", { id: String(b) })}
            >
              {nameB}
            </button>
          </>
        }
      />
      <Properties>
        <PropertyRow label={t("inspector.lane.length")}>
          {length ?? "—"}
          {mismatch && (
            <Chip warn title={t("inspector.lane.length_differs")}>
              !
            </Chip>
          )}
        </PropertyRow>
        <PropertyRow label={t("inspector.lane.distance")}>{distance.toFixed(1)}</PropertyRow>
        <PropertyRow label={t("inspector.lane.bridge")}>
          {lane?.bridge ? t("core.value.yes") : t("inspector.lane.no")}
        </PropertyRow>
      </Properties>
      <div className="ins-actions">
        <button type="button" onClick={() => void deleteSelection()}>
          {t("inspector.lane.cut")}
        </button>
        {mismatch && (
          <button type="button" onClick={() => void applyOp({ type: "NormaliseLaneLength", a, b })}>
            {t("inspector.lane.reset_length")}
          </button>
        )}
      </div>
    </>
  );
}
