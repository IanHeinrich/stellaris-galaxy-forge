import type { SystemNode } from "../../../../generated/SystemNode";
import { useT } from "../../../../store/app/languageStore";
import { flagFilter, useHiddenContentLines } from "../../flags/flagLists";
import { InspectorList } from "../../InspectorList";
import { Empty, Section } from "../../parts";

/**
 * The system's flags, led by what galaxy generation hid here; open whenever it hid something.
 * `flags` lists others in place of the system's own.
 */
export function FlagsSection({
  system,
  flags = system.flags.map((f) => f.name),
}: {
  system: SystemNode;
  flags?: readonly string[];
}) {
  const t = useT();
  const hidden = useHiddenContentLines(system.id);
  return (
    <Section
      id="system.flags"
      title={t("system.flags.title")}
      count={flags.length}
      startClosed={hidden.length === 0}
    >
      {hidden.map((line) => (
        <div key={line} className="ins-line">
          {line}
        </div>
      ))}
      {flags.length === 0 ? (
        <Empty>{t("system.flags.none")}</Empty>
      ) : (
        <div className="ins-flags mono">
          <InspectorList
            id="system.flags"
            items={flags}
            itemKey={(flag) => flag}
            filter={flagFilter(flags, (flag) => flag)}
            row={(flag) => <div>{flag}</div>}
          />
        </div>
      )}
    </Section>
  );
}
