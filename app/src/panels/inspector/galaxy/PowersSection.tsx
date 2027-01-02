import type { ReactNode } from "react";
import { useT } from "../../../store/app/languageStore";
import { useDiplomacyMapStore } from "../../../store/empires/diplomacyMapStore";
import { useHeavenStore } from "../../../store/empires/heavenStore";
import { federationEntry, warEntry } from "../../../store/empires/powerPages";
import { useInspectorStore } from "../../../store/inspectorStore";
import { retryPage, usePage } from "../../../store/pages/usePage";
import { EmpireRow } from "../../diplomacy/EmpireRows";
import { ReadLine } from "../../ReadLine";
import { InspectorList } from "../InspectorList";
import { DrillRow, Section } from "../parts";
import "../../diplomacy/diplomacy.css";

function Row({ name, tail, onOpen }: { name: string; tail?: ReactNode; onOpen: () => void }) {
  return (
    <DrillRow className="ins-prow dip-row" onOpen={onOpen}>
      <span className="dip-row-name">{name}</span>
      {tail !== undefined && <span className="muted">{tail}</span>}
    </DrillRow>
  );
}

/** The ways to see how every empire stands with the others: the map's colours and the grid. */
function RelationsSection() {
  const t = useT();
  const { show, openGrid } = useDiplomacyMapStore.getState();
  return (
    <Section id="galaxy.relations" title={t("diplomacy.pages.relations")}>
      <div className="dip-ways">
        <button type="button" onClick={() => show()}>
          {t("diplomacy.map.show")}
        </button>
        <button type="button" onClick={openGrid}>
          {t("diplomacy.map.grid")}
        </button>
      </div>
    </Section>
  );
}

/** Opens the window that sets up a War in Heaven, or says that one is coming. */
function HeavenButton() {
  const t = useT();
  const read = usePage("warInHeaven", null);
  const stage = read.kind === "ready" ? read.value.stage : "none";
  if (stage === "begun") return null;
  if (stage === "coming") {
    return <p className="muted ins-empty">{t("diplomacy.heaven.coming")}</p>;
  }
  return (
    <div className="dip-war-actions">
      <button
        type="button"
        className="edit-field"
        onClick={() => useHeavenStore.getState().open()}
      >
        {t("diplomacy.heaven.open")}
      </button>
    </div>
  );
}

/** A save's wars, federations and fallen empires, each opening its page. A list of none is left out. */
export function PowersSection() {
  const t = useT();
  const open = useInspectorStore((s) => s.open);
  const read = usePage("powers", null);
  if (read.kind === "waiting") return null;
  if (read.kind !== "ready") {
    return (
      <ReadLine
        read={read}
        waiting=""
        failed={(error) => t("diplomacy.pages.unreadable", { error })}
        className="muted ins-empty"
        onRetry={retryPage("powers", null)}
      />
    );
  }
  const warName = (name: string) => (name === "" ? t("diplomacy.war.unnamed_page") : name);
  const { wars, federations, fallen } = read.value;
  return (
    <>
      {wars.length > 0 && (
        <Section id="galaxy.wars" title={t("diplomacy.pages.wars")}>
          <InspectorList
            id="galaxy.wars.rows"
            items={wars}
            itemKey={({ id }) => id}
            row={(war) => (
              <Row
                name={warName(war.name)}
                tail={war.since && t("diplomacy.war.since", { date: war.since })}
                onOpen={() => open(warEntry(war.id, warName(war.name)))}
              />
            )}
          />
        </Section>
      )}
      {federations.length > 0 && (
        <Section id="galaxy.federations" title={t("diplomacy.pages.federations")}>
          <InspectorList
            id="galaxy.federations.rows"
            items={federations}
            itemKey={({ id }) => id}
            row={({ id, name, members }) => (
              <Row
                name={name}
                tail={t("diplomacy.pages.members", { n: members })}
                onOpen={() => open(federationEntry(id, name))}
              />
            )}
          />
        </Section>
      )}
      {fallen.length > 0 && (
        <Section id="galaxy.fallen" title={t("diplomacy.pages.fallen")}>
          <InspectorList
            id="galaxy.fallen.rows"
            items={fallen}
            itemKey={({ country }) => country}
            row={({ country, awake }) => (
              <EmpireRow
                country={country}
                tag={t(awake ? "diplomacy.pages.awake" : "diplomacy.pages.asleep")}
              />
            )}
          />
          <HeavenButton />
        </Section>
      )}
      <RelationsSection />
    </>
  );
}
