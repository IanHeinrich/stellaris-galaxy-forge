import type { FormEvent } from "react";
import type { ExportReport } from "../../generated/ExportReport";
import type { ScenarioProfile } from "../../generated/ScenarioProfile";
import { useFileSessionStore } from "../../store/fileSessionStore";
import { systemNameOf, useGalaxyStore } from "../../store/galaxyStore";
import { useGameDataStore } from "../../store/gameDataStore";
import { useT } from "../../store/app/languageStore";
import { standingProfile } from "../../store/file/paintModStore";
import { Dialog, DialogFrame } from "../Dialog";
import { HelpLink } from "../HelpLink";
import {
  CATEGORY_LABELS,
  countsSummary,
  fallenEmpiresSummary,
  homeInitializerLines,
  omittedLines,
  seatsSummary,
} from "./exportReport";
import "./open.css";
import { PaintChoice } from "./PaintChoice";
import { messageText } from "../../lib/i18n";
import { listed } from "../../lib/text";

/** What the export under `profile` carries over and what it leaves out, one row per fact that applies. */
export function ExportReportRows({
  report,
  profile,
}: {
  report: ExportReport;
  profile: ScenarioProfile;
}) {
  const t = useT();
  const systems = useGalaxyStore((s) => s.systems);
  const names = useGameDataStore((s) => s.names);
  const nameOf = (id: number) =>
    systems.has(id)
      ? systemNameOf(systems, names, id)
      : t("core.entity.system", { id: String(id) });
  const dropped = report.dropped_summary ?? null;
  const fallen = fallenEmpiresSummary(report);
  const omitted = omittedLines(report);
  const counts = countsSummary(report);
  const needs = listed(
    report.sources.map((s) => s.source),
    "comma",
  );
  const homes = homeInitializerLines(report, nameOf, profile);
  return (
    <dl className="export-report">
      <dt>{t("file.export.seats_label")}</dt>
      <dd>{seatsSummary(report, nameOf)}</dd>
      <dt>{t("file.export.systems_label")}</dt>
      <dd>
        {report.by_category
          .map((c) =>
            t("file.export.category_count", {
              category: t(CATEGORY_LABELS[c.category]),
              systems: String(c.systems),
            }),
          )
          .join(" · ")}
      </dd>
      {fallen !== null && (
        <>
          <dt>{t("file.export.fallen_label")}</dt>
          <dd>{fallen}</dd>
        </>
      )}
      {omitted.length > 0 && (
        <>
          <dt>{t("file.export.left_out_label")}</dt>
          <dd>{omitted.join(" ")}</dd>
        </>
      )}
      {counts !== null && (
        <>
          <dt>{t("file.export.counts_label")}</dt>
          <dd>{counts}</dd>
        </>
      )}
      {dropped !== null && (
        <>
          <dt>{t("file.export.dropped_label")}</dt>
          <dd>{messageText(dropped)}</dd>
        </>
      )}
      {needs !== "" && (
        <>
          <dt>{t("file.export.needs_label")}</dt>
          <dd>{needs}</dd>
        </>
      )}
      {homes.review !== "" && (
        <>
          <dt>{t("file.export.home_review_label")}</dt>
          <dd>{homes.review}</dd>
        </>
      )}
      {homes.replaced.length > 0 && (
        <>
          <dt>{t("file.export.home_replaced_label")}</dt>
          <dd>{homes.replaced.join(" ")}</dd>
        </>
      )}
    </dl>
  );
}

/** The report, the profile box and the two ways out; Enter exports under the profile the box says. */
export function ExportForm({
  report,
  profile,
}: {
  report: ExportReport;
  profile: ScenarioProfile;
}) {
  const t = useT();
  const confirmExport = useFileSessionStore((s) => s.confirmExport);

  const submit = (e: FormEvent) => {
    e.preventDefault();
    void confirmExport(standingProfile());
  };
  return (
    <DialogFrame
      title={t("file.export.title")}
      aside={<HelpLink place="exportScenario" topic={t("file.export.title")} />}
      onSubmit={submit}
      actions={
        <>
          <button type="button" onClick={() => void confirmExport(null)}>
            {t("file.export.cancel")}
          </button>
          <button type="submit" className="primary">
            {t("file.export.export")}
          </button>
        </>
      }
    >
      <ExportReportRows report={report} profile={profile} />
      <PaintChoice />
    </DialogFrame>
  );
}

/** What an export of the open save would carry over, before the file dialog asks where to put it. */
export function ExportDialog() {
  const t = useT();
  const pending = useFileSessionStore((s) => s.pendingExport);
  const confirmExport = useFileSessionStore((s) => s.confirmExport);
  if (pending === null) return null;

  const cancel = () => void confirmExport(null);
  return (
    <Dialog className="dialog" label={t("file.export.title")} onClose={cancel} onDismiss={cancel}>
      <ExportForm report={pending.report} profile={pending.profile} />
    </Dialog>
  );
}
