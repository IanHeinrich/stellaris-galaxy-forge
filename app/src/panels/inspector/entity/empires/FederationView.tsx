import { useT } from "../../../../store/app/languageStore";
import type { Entry } from "../../../../store/inspectorStore";
import { retryPage, usePage } from "../../../../store/pages/usePage";
import { EmpireRows } from "../../../diplomacy/EmpireRows";
import { ReadLine } from "../../../ReadLine";
import { PageHead } from "../../PageHead";
import { Group, Properties, PropertyRow } from "../../parts";
import "../../../diplomacy/diplomacy.css";

/** A federation: how far it has come, and who is in it. */
export function FederationView({ entry: { ref, label } }: { entry: Entry }) {
  const t = useT();
  const id = ref.kind === "federation" ? ref.id : -1;
  const read = usePage("federation", id, ref.kind === "federation");
  if (read.kind !== "ready") {
    return (
      <>
        <PageHead name={label} />
        <ReadLine
          read={read}
          waiting={t("diplomacy.federation.reading")}
          failed={(error) => t("diplomacy.federation.unreadable", { error })}
          className="muted ins-empty"
          onRetry={retryPage("federation", id)}
        />
      </>
    );
  }
  const federation = read.value;
  const { members, associates } = federation;
  return (
    <>
      <PageHead name={federation.name} sub={federation.kind} />
      <Properties>
        {federation.since !== undefined && (
          <PropertyRow label={t("diplomacy.federation.since")}>{federation.since}</PropertyRow>
        )}
        <PropertyRow label={t("diplomacy.federation.level")}>{federation.level}</PropertyRow>
        <PropertyRow label={t("diplomacy.federation.experience")}>
          {Math.round(federation.experience)}
        </PropertyRow>
        <PropertyRow label={t("diplomacy.federation.cohesion")}>
          {Math.round(federation.cohesion)}
        </PropertyRow>
      </Properties>
      <Group
        id="federation.members"
        title={t("diplomacy.federation.members")}
        tail={String(members.length)}
      >
        <EmpireRows
          id="federation.members"
          countries={members}
          head={federation.president}
          role={t("diplomacy.pages.president")}
        />
      </Group>
      {associates.length > 0 && (
        <Group
          id="federation.associates"
          title={t("diplomacy.federation.associates")}
          tail={String(associates.length)}
        >
          <EmpireRows id="federation.associates" countries={associates} />
        </Group>
      )}
    </>
  );
}
