import type { SystemNode } from "../../../../generated/SystemNode";
import { useT } from "../../../../store/app/languageStore";
import { useFlagFilter, useHiddenContentLines } from "../../flags/flagLists";
import { Empty, Section } from "../../parts";

const byName = (flag: string) => flag;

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
  const { field, listed } = useFlagFilter(flags, byName);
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
        <>
          {field}
          <div className="ins-flags mono">
            {listed.map((f) => (
              <div key={f}>{f}</div>
            ))}
          </div>
        </>
      )}
    </Section>
  );
}
