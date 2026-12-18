import type { InitializerView } from "../../generated/InitializerView";
import { useGameDataStore } from "../../store/gameDataStore";
import { useT } from "../../store/languageStore";
import { RANDOM_KEY, useInitializerBrowserStore } from "../../store/initializerBrowserStore";
import { Icon } from "../parts";
import { entryLabel, RANDOM_LABEL, sourceBadge } from "./rows";

function StarGlyph({ entry }: { entry: InitializerView | null }) {
  const starClasses = useGameDataStore((s) => s.starClasses);
  const key = entry?.class;
  const texture = key === null || key === undefined ? undefined : starClasses.get(key)?.texture_key;
  return <Icon className="ib-star" keys={texture ? [texture] : []} glyph="★" />;
}

/** What one initializer's row shows, `null` standing for random. */
export function Row({
  entry,
  used,
  current,
}: {
  entry: InitializerView | null;
  used: number;
  current: boolean;
}) {
  const t = useT();
  const names = useGameDataStore((s) => s.names);
  const pinned = useInitializerBrowserStore((s) => s.pinned);
  const defaultKey = useInitializerBrowserStore((s) => s.defaultKey);
  const togglePin = useInitializerBrowserStore((s) => s.togglePin);
  const key = entry === null ? RANDOM_KEY : entry.name;
  const label = entry === null ? null : entryLabel(entry, names);
  const pin = pinned.includes(key);
  const isDefault = entry === null ? defaultKey === null : entry.name === defaultKey;
  return (
    <>
      <StarGlyph entry={entry} />
      <span className="ib-names">
        <span className="ib-key mono">{entry === null ? t(RANDOM_LABEL) : entry.name}</span>
        {label !== null && <span className="ib-label">{label}</span>}
      </span>
      <span className="ib-badges">
        {used > 0 && (
          <span className="ib-badge" title={t("fields.initializers.used_title", { n: used })}>
            {used}×
          </span>
        )}
        {entry?.usage != null && <span className="ib-badge kind">{entry.usage}</span>}
        {entry !== null && entry.planet_count > 0 && (
          <span
            className="ib-badge"
            title={t("fields.initializers.bodies_title", { n: entry.planet_count })}
          >
            {t("fields.initializers.bodies_badge", { n: String(entry.planet_count) })}
          </span>
        )}
        {entry !== null && (
          <span className="ib-badge file" title={entry.source}>
            {sourceBadge(entry.source)}
          </span>
        )}
      </span>
      {isDefault && <span className="ib-default">{t("fields.initializers.default")}</span>}
      {current && <span className="ib-current">{t("fields.initializers.current")}</span>}
      {entry !== null && (
        <button
          type="button"
          tabIndex={-1}
          className={`link ib-pin${pin ? " on" : ""}`}
          aria-label={t(pin ? "fields.initializers.unpin_named" : "fields.initializers.pin_named", {
            name: entry.name,
          })}
          title={t(pin ? "fields.initializers.unpin_titled" : "fields.initializers.pin_titled")}
          onMouseDown={(e) => e.stopPropagation()}
          onClick={() => togglePin(key)}
        >
          {pin ? "★" : "☆"}
        </button>
      )}
    </>
  );
}
