import type { ArchaeologySite } from "../../../../generated/ArchaeologySite";
import { siteName } from "../../../../lib/details/labels";
import { useGameDataStore } from "../../../../store/gameDataStore";
import { useT } from "../../../../store/app/languageStore";
import { Empty, Section } from "../../parts";

/**
 * The digs standing in the system, by the type the site itself names; `systemKinds` those an
 * initializer places on the system and no body.
 */
export function SiteSection({
  sites,
  systemKinds = [],
}: {
  sites: ArchaeologySite[];
  systemKinds?: readonly string[];
}) {
  const t = useT();
  const names = useGameDataStore((s) => s.names);
  const count = sites.length + systemKinds.length;
  return (
    <Section id="system.sites" title={t("system.sites.title")} count={count}>
      {count === 0 ? (
        <Empty>{t("system.sites.none")}</Empty>
      ) : (
        <>
          {sites.map((site) => (
            <div key={site.id} className="ins-line">
              <span>{siteName(site.kind, names)}</span>
              <span className="muted mono">#{site.id}</span>
            </div>
          ))}
          {systemKinds.map((kind, i) => (
            <div key={`${kind}-${i}`} className="ins-line">
              <span>{siteName(kind, names)}</span>
              <span className="muted">{t("system.sites.on_system")}</span>
            </div>
          ))}
        </>
      )}
    </Section>
  );
}
