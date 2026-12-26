import { useEffect, useMemo } from "react";
import { NULL_ID } from "../../../../generated/constants";
import { failed } from "../../../../lib/read";
import { useT } from "../../../../store/app/languageStore";
import { useDetailsStore } from "../../../../store/detailsStore";
import type { Listed } from "./bodySources";

/** Body `id` in system `system`'s read details, asked for while the page is up. */
export function useListed(system: number, id: number): Listed {
  const details = useDetailsStore((s) => s.details.get(system));
  const refused = useDetailsStore((s) => s.failed.get(system));
  const request = useDetailsStore((s) => s.request);
  const version = useDetailsStore((s) => s.version);
  const t = useT();
  const reading = t("entity.body_page.reading_system");
  const gone = t("entity.body_page.body_gone");
  useEffect(() => {
    if (system !== NULL_ID) request([system]);
  }, [system, request, version]);
  return useMemo(() => {
    if (system === NULL_ID) return { waiting: gone, settled: true };
    if (details === undefined) {
      return refused === undefined
        ? { waiting: reading, settled: false }
        : { waiting: reading, settled: true, unread: failed(refused) };
    }
    const summary = details.planets.find((p) => p.id === id);
    if (summary === undefined) return { waiting: gone, settled: true };
    return { details, summary };
  }, [system, details, refused, id, reading, gone]);
}
