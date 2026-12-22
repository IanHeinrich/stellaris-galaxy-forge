import type { SystemNode } from "../../../../../generated/SystemNode";
import type { MessageKey } from "../../../../../lib/i18n";
import {
  BASE_SITES,
  basesBeside,
  baseSite,
  CLAN_NUMBERS,
  clanHomes,
  homeBeside,
  type BaseSite,
} from "../../../../../lib/marauder";
import { useSystemNames } from "../../../../../store/browserRows";
import { useEditorStore } from "../../../../../store/editorStore";
import { useGalaxyStore } from "../../../../../store/galaxyStore";
import { useT } from "../../../../../store/languageStore";
import { EditButton, EditSelect } from "../../../../EditControls";
import { richMessage } from "../../../../richMessage";
import { Section } from "../../../parts";
import { Hinted } from "../../../states";
import { CLAN_CARD } from "./sectionCopy";

/** What the section says of a base with no home of its clan on a lane. */
export const NO_HOME_BESIDE: MessageKey = "system.marauder.no_home_beside";

export const ADD_BASES: MessageKey = "system.marauder.add_bases";

/**
 * The marauder clan a scenario system is part of: a home, whose bases the section lists or
 * offers to add, whose clan the select renumbers and the button removes, or a raid base, which
 * names its home.
 */
export function MarauderSection({ system }: { system: SystemNode }) {
  if (system.marauder === null) return null;
  return "home" in system.marauder ? (
    <Home system={system} clan={system.marauder.home} />
  ) : (
    <Base system={system} clan={system.marauder.base} />
  );
}

function Home({ system, clan }: { system: SystemNode; clan: number }) {
  const t = useT();
  const renumberMarauderClan = useEditorStore((s) => s.renumberMarauderClan);
  const removeMarauderClan = useEditorStore((s) => s.removeMarauderClan);
  const addMarauderBases = useEditorStore((s) => s.addMarauderBases);
  const select = useEditorStore((s) => s.select);
  const systems = useGalaxyStore((s) => s.systems);
  const bases = basesBeside(system, systems);
  const baseNames = useSystemNames(bases.map((b) => b.id));
  const bySite = new Map<BaseSite, { id: number; name: string }>();
  bases.forEach((b, i) => {
    const wanted = baseSite(b);
    const site = bySite.has(wanted) ? BASE_SITES.find((s) => !bySite.has(s)) : wanted;
    if (site !== undefined) bySite.set(site, { id: b.id, name: baseNames[i] });
  });
  const missing = BASE_SITES.some((site) => !bySite.has(site));
  const homes = clanHomes(systems);
  const heldByAnother = (n: number) => (homes.get(n) ?? []).some((id) => id !== system.id);
  return (
    <Section id="system.marauder" title={t("system.marauder.title", { clan: String(clan) })}>
      <div className="muted ins-hint">
        <Hinted label={t("system.marauder.label")} hint={t(CLAN_CARD)}>
          {t("system.marauder.home_line", { clan: String(clan) })}
        </Hinted>
      </div>
      {BASE_SITES.map((site) => {
        const base = bySite.get(site);
        return (
          <div className="ins-line" key={site}>
            {richMessage(
              "system.marauder.outpost",
              {
                base:
                  base === undefined ? (
                    t("system.marauder.missing")
                  ) : (
                    <button
                      type="button"
                      className="link"
                      title={t("system.marauder.select_outpost")}
                      onClick={() => void select(base.id)}
                    >
                      {base.name}
                    </button>
                  ),
              },
              { site: String(site) },
            )}
          </div>
        );
      })}
      {missing && (
        <div className="ins-actions">
          <EditButton
            sends={["AddSystem", "AddLanes"]}
            onClick={() => void addMarauderBases(system.id)}
          >
            {t(ADD_BASES)}
          </EditButton>
        </div>
      )}
      <div className="ins-fe-zone">
        <label>
          {t("system.marauder.clan")}
          <EditSelect
            sends="SetInitializer"
            aria-label={t("system.marauder.label")}
            value={clan}
            onChange={(e) => void renumberMarauderClan(system.id, Number(e.currentTarget.value))}
          >
            {CLAN_NUMBERS.map((n) => (
              <option key={n} value={n} disabled={heldByAnother(n)}>
                {heldByAnother(n) ? t("system.marauder.clan_in_use", { n: String(n) }) : n}
              </option>
            ))}
          </EditSelect>
        </label>
      </div>
      <div className="ins-actions">
        <EditButton sends="SetInitializer" onClick={() => void removeMarauderClan(clan)}>
          {t("system.marauder.remove")}
        </EditButton>
      </div>
    </Section>
  );
}

function Base({ system, clan }: { system: SystemNode; clan: number }) {
  const t = useT();
  const systems = useGalaxyStore((s) => s.systems);
  const select = useEditorStore((s) => s.select);
  const home = homeBeside(system, systems);
  const [homeName] = useSystemNames(home === null ? [] : [home.id]);
  return (
    <Section id="system.marauder" title={t("system.marauder.title", { clan: String(clan) })}>
      <div className="ins-line">{t("system.marauder.outpost_of", { clan: String(clan) })}</div>
      {home === null ? (
        <div className="ins-warn">{t(NO_HOME_BESIDE)}</div>
      ) : (
        <div className="ins-line">
          {richMessage("system.marauder.home_is", {
            home: (
              <button
                type="button"
                className="link"
                title={t("system.marauder.select_home")}
                onClick={() => void select(home.id)}
              >
                {homeName}
              </button>
            ),
          })}
        </div>
      )}
    </Section>
  );
}
