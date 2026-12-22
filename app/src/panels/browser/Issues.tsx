import type { Sends } from "../../lib/knownProblems";
import { EditButton } from "../EditControls";
import type { Severity } from "../../generated/Severity";
import { issueAnchor } from "../../lib/guideLinks";
import { msg, type MessageKey } from "../../lib/i18n";
import { issueMessage, type AppIssue, type AppIssueCode } from "../../lib/issues";
import { issueCopy, issueGroups, issueTitle } from "../../store/browserRows";
import { useEditorStore } from "../../store/editorStore";
import { useCanEdit, useFileSessionStore } from "../../store/fileSessionStore";
import { systemNameOf, useGalaxyStore } from "../../store/galaxyStore";
import { useGameDataStore } from "../../store/gameDataStore";
import { useT } from "../../store/languageStore";
import {
  baselineIssues,
  filteredIssues,
  newIssues,
  useIssuesStore,
  type IssueFilter,
} from "../../store/issuesStore";
import { openReservedSpawnsWorkshop } from "../paintMod";
import { HelpLink } from "../HelpLink";
import { Select } from "../Select";
import { useCollapse } from "./collapse";
import { Action, Group, Row } from "./rows";

const FILTER_LABELS: Record<IssueFilter, MessageKey> = {
  new: "browser.issues.filter_new",
  baseline: "browser.issues.filter_baseline",
  all: "browser.issues.filter_all",
};

/** What an empty list means, which depends on what was asked for. */
const EMPTY_LABELS: Record<IssueFilter, MessageKey> = {
  new: "browser.issues.empty_new",
  baseline: "browser.issues.empty_baseline",
  all: "browser.issues.empty_all",
};

const SEVERITY_LABELS: Record<Severity, MessageKey> = {
  error: "browser.issues.severity_error",
  warning: "browser.issues.severity_warning",
  info: "browser.issues.severity_info",
};

function FilterButton({ filter, count }: { filter: IssueFilter; count: number }) {
  const t = useT();
  const current = useIssuesStore((s) => s.filter);
  const setFilter = useIssuesStore((s) => s.setFilter);
  return (
    <button type="button" aria-pressed={current === filter} onClick={() => setFilter(filter)}>
      {t("browser.issues.filter_count", { label: t(FILTER_LABELS[filter]), count: String(count) })}
    </button>
  );
}

function CodeFilter({ codes }: { codes: AppIssueCode[] }) {
  const t = useT();
  const code = useIssuesStore((s) => s.code);
  const setCode = useIssuesStore((s) => s.setCode);
  if (codes.length < 2) return null;
  return (
    <Select<AppIssueCode | "">
      className="browser-code-filter"
      label={t("browser.issues.filter_kind")}
      value={code ?? ""}
      choices={[
        { value: "", label: "browser.issues.every_kind" },
        ...codes.map((c) => ({ value: c, text: issueTitle(c) })),
      ]}
      onChange={(next) => setCode(next === "" ? null : next)}
    />
  );
}

/** A row's own severity, for a group whose rows do not all share one. */
function SeverityDot({ severity }: { severity: Severity }) {
  const t = useT();
  const label = t(SEVERITY_LABELS[severity]);
  return <span className={`browser-dot ${severity}`} role="img" aria-label={label} title={label} />;
}

/** What a row can do about its issue, by code; most codes have nothing but the jump. */
function IssueFix({ issue }: { issue: AppIssue }) {
  const t = useT();
  const updateEmpireCounts = useEditorStore((s) => s.updateEmpireCounts);
  const promptFeZoneFit = useEditorStore((s) => s.promptFeZoneFit);
  const addMarauderBases = useEditorStore((s) => s.addMarauderBases);
  const resetFeLinks = useEditorStore((s) => s.resetFeLinks);
  const dropDanglingFeLinks = useEditorStore((s) => s.dropDanglingFeLinks);
  const joinIslands = useEditorStore((s) => s.joinIslands);
  const renumberWormholePair = useEditorStore((s) => s.renumberWormholePair);
  const renumbers = useCanEdit("wormhole_pairs");
  const { code } = issue;
  const [first, second] = issue.systems;
  const fix: { label: MessageKey; sends: Sends | null; run: () => unknown } | null =
    code === "header_empire_count"
      ? {
          label: "browser.issues.fix_update_counts",
          sends: "SetHeaderKeys",
          run: updateEmpireCounts,
        }
      : code === "fe_zone_no_automatic"
        ? { label: "browser.issues.fix_fit_zones", sends: "SetFeZone", run: promptFeZoneFit }
        : code === "reserved_spawns_missing"
          ? { label: "browser.issues.fix_subscribe", sends: null, run: openReservedSpawnsWorkshop }
          : code === "marauder_bases_missing" && first !== undefined
            ? {
                label: "browser.issues.fix_add_outposts",
                sends: ["AddSystem", "AddLanes"],
                run: () => addMarauderBases(first),
              }
            : code === "fe_link_isolated" && first !== undefined
              ? {
                  label: "browser.issues.fix_nearest",
                  sends: "SetFeLinks",
                  run: () => resetFeLinks(first),
                }
              : code === "fe_link_dangling" && first !== undefined
                ? {
                    label: "browser.issues.fix_unlink",
                    sends: "SetFeLinkFlags",
                    run: () => dropDanglingFeLinks(first),
                  }
                : code === "disconnected"
                  ? {
                      label: "browser.issues.fix_join_islands",
                      sends: "AddLanePairs",
                      run: joinIslands,
                    }
                  : code === "bypass_slot_shared" &&
                      renumbers &&
                      first !== undefined &&
                      second !== undefined
                    ? {
                        label: "browser.issues.fix_renumber",
                        sends: ["RemoveWormholePair", "AddWormholePair"],
                        run: () => renumberWormholePair(first, second),
                      }
                    : null;
  if (fix === null) return null;
  return (
    <EditButton sends={fix.sends} className="browser-fix" onClick={() => void fix.run()}>
      {t(fix.label)}
    </EditButton>
  );
}

/** A save that stopped here, and the two ways out of it. */
function PausedSaveBar() {
  const t = useT();
  const paused = useFileSessionStore((s) => s.pausedSave);
  const resume = useFileSessionStore((s) => s.resumePausedSave);
  const dismiss = useFileSessionStore((s) => s.dismissPausedSave);
  if (paused === null) return null;
  return (
    <div className="browser-paused">
      <span>
        {t("browser.issues.paused", { issues: msg("counts.issue", { n: paused.count }) })}
      </span>
      <button type="button" onClick={() => void resume()}>
        {t("browser.issues.save_anyway")}
      </button>
      <button type="button" onClick={dismiss}>
        {t("browser.issues.dismiss")}
      </button>
    </div>
  );
}

/** The validator's findings: what the file arrived with sits behind its own filter button. */
export function Issues() {
  const t = useT();
  const status = useFileSessionStore((s) => s.status);
  const issues = useIssuesStore((s) => s.issues);
  const setSelection = useEditorStore((s) => s.setSelection);
  const jumpTo = useEditorStore((s) => s.jumpTo);
  const baseline = useIssuesStore((s) => s.baseline);
  const filter = useIssuesStore((s) => s.filter);
  const code = useIssuesStore((s) => s.code);
  const systems = useGalaxyStore((s) => s.systems);
  const names = useGameDataStore((s) => s.names);
  const attention = useIssuesStore((s) => s.attention);
  const settle = useIssuesStore((s) => s.settle);
  const collapse = useCollapse("issues");

  if (status !== "ready") return null;
  const nameOf = (id: number): string => systemNameOf(systems, names, id);
  // The jump selects the system it lands on, so the whole set is put back afterwards.
  const go = async (issue: AppIssue): Promise<void> => {
    if (issue.systems.length === 0) return;
    await jumpTo(issue.systems[0]);
    await setSelection(issue.systems, "replace");
  };
  const fresh = newIssues(issues, baseline);
  const atLoad = baselineIssues(issues, baseline);
  const shown = filteredIssues(issues, baseline, filter, code);
  const codes = [...new Set(issues.map((i) => i.code))];

  return (
    <div
      className={attention ? "browser browser-attention" : "browser"}
      onPointerDown={settle}
      onFocus={settle}
    >
      <PausedSaveBar />
      <div className="browser-filters">
        <FilterButton filter="new" count={fresh.length} />
        <FilterButton filter="baseline" count={atLoad.length} />
        <FilterButton filter="all" count={issues.length} />
        <CodeFilter codes={codes} />
      </div>
      {shown.length === 0 && (
        <div className="muted">
          {code === null ? t(EMPTY_LABELS[filter]) : t("browser.issues.none_of_kind")}
        </div>
      )}
      {issueGroups(shown, nameOf).map((group) => {
        const copy = issueCopy(group.code);
        return (
          <Group
            key={group.code}
            label={group.title}
            count={group.rows.length}
            error={group.error}
            help={<HelpLink place="issues" anchor={issueAnchor(group.code)} topic={group.title} />}
            note={
              <>
                {copy.why}
                <span className="browser-group-fix">{copy.fix}</span>
              </>
            }
            open={!collapse.collapsed(group.code)}
            onToggle={() => collapse.toggle(group.code)}
          >
            {group.rows.map(({ issue, systems: named }, i) => {
              const here = issue.systems.length > 0;
              return (
                <Row
                  key={`${group.code}-${i}`}
                  lead={group.mixed ? <SeverityDot severity={issue.severity} /> : undefined}
                  name={here ? named : issueMessage(issue)}
                  title={issueMessage(issue)}
                  subline={here && copy.detail ? issueMessage(issue) : undefined}
                  stacked
                  onName={here ? () => void go(issue) : null}
                  actions={
                    <>
                      <IssueFix issue={issue} />
                      {here && (
                        <Action
                          glyph="⌖"
                          label={t("browser.issues.focus")}
                          onClick={() => void go(issue)}
                        />
                      )}
                    </>
                  }
                />
              );
            })}
          </Group>
        );
      })}
    </div>
  );
}
