import type { SpecialKind } from "../../../../generated/SpecialKind";
import type { SystemNode } from "../../../../generated/SystemNode";
import { t } from "../../../../lib/i18n";
import { kindTitle } from "../../../../lib/special";

/** What a chip or a line naming one of a system's kinds says on hover. */
export function kindHover(system: SystemNode, kind: SpecialKind): string {
  const initializer = system.initializer || t("system.kind_hover.no_initializer");
  const behind =
    system.flags.length > 0
      ? t("system.kind_hover.with_flags", {
          initializer,
          flags: system.flags.map((f) => f.name).join(", "),
        })
      : initializer;
  return t("system.kind_hover.line", { title: kindTitle(kind), behind });
}
