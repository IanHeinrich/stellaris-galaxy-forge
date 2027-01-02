import { useState } from "react";
import type { WarInHeaven } from "../../generated/WarInHeaven";
import { awakeOne, canStart, conditions, rivals, starters } from "../../lib/empires/warInHeaven";
import { useT } from "../../store/app/languageStore";
import { countryNameIn, useCountryLabel } from "../../store/browserRows";
import { startWarInHeaven, useHeavenStore } from "../../store/empires/heavenStore";
import { useGalaxyStore } from "../../store/galaxyStore";
import { retryPage, usePage } from "../../store/pages/usePage";
import { ComboField } from "../ComboField";
import { Dialog, DialogFrame } from "../Dialog";
import { ReadLine } from "../ReadLine";
import { Properties, PropertyRow } from "../inspector/parts";
import { EmpireSymbol } from "./EmpireSymbol";
import "../panels.css";
import "./diplomacy.css";

function Frame({ actions, children }: { actions: React.ReactNode; children: React.ReactNode }) {
  const t = useT();
  const close = useHeavenStore((s) => s.close);
  const title = t("diplomacy.heaven.title");
  return (
    <Dialog
      className="dialog dip-heaven"
      scrim="launch over-window"
      label={title}
      onClose={close}
      onDismiss={close}
    >
      <DialogFrame title={title} bodyClassName="dip-heaven-body" actions={actions}>
        {children}
      </DialogFrame>
    </Dialog>
  );
}

function CloseButton({ label }: { label: string }) {
  const close = useHeavenStore((s) => s.close);
  return (
    <button type="button" onClick={close}>
      {label}
    </button>
  );
}

/** One of the two empires, picked from `choices`. */
function PowerField({
  label,
  country,
  choices,
  onPick,
}: {
  label: string;
  country: number;
  choices: readonly number[];
  onPick: (country: number) => void;
}) {
  const t = useT();
  const countries = useGalaxyStore((s) => s.countries);
  return (
    <ComboField
      label={label}
      value={useCountryLabel(country)}
      items={choices.map((each) => ({
        key: String(each),
        label: countryNameIn(countries, each),
        icon: <EmpireSymbol country={each} />,
      }))}
      title={t("diplomacy.heaven.pick")}
      more={t("entity.empire_field.more")}
      empty={t("entity.empire_field.empty")}
      onPick={(key) => onPick(Number(key))}
    />
  );
}

/** Picks who wakes first and who wakes to fight it. */
function Setup({ save }: { save: WarInHeaven }) {
  const t = useT();
  const awake = awakeOne(save);
  const able = starters(save).map(({ country }) => country);
  const [picked, setPicked] = useState({ first: able[0], rival: -1 });
  const against = rivals(save, picked.first).map(({ country }) => country);
  const rival = against.includes(picked.rival) ? picked.rival : against[0];
  const awakeName = useCountryLabel(awake?.country ?? -1);
  return (
    <Frame
      actions={
        <>
          <CloseButton label={t("diplomacy.heaven.cancel")} />
          <button
            type="button"
            className="primary"
            onClick={() => void startWarInHeaven(picked.first, rival)}
          >
            {t("diplomacy.heaven.start")}
          </button>
        </>
      }
    >
      <p>
        {awake === undefined
          ? t("diplomacy.heaven.text")
          : t("diplomacy.heaven.text_awake", { name: awakeName })}
      </p>
      <Properties>
        {awake === undefined && (
          <PropertyRow label={t("diplomacy.heaven.first")}>
            <PowerField
              key={`first ${picked.first}`}
              label={t("diplomacy.heaven.first")}
              country={picked.first}
              choices={able}
              onPick={(first) => setPicked({ first, rival })}
            />
          </PropertyRow>
        )}
        <PropertyRow label={t("diplomacy.heaven.rival")}>
          <PowerField
            key={`rival ${rival}`}
            label={t("diplomacy.heaven.rival")}
            country={rival}
            choices={against}
            onPick={(next) => setPicked({ ...picked, rival: next })}
          />
        </PropertyRow>
      </Properties>
      <Properties>
        {awake === undefined && (
          <PropertyRow label={t("diplomacy.heaven.first_wakes")}>
            {t("diplomacy.heaven.by_day", { day: "3" })}
          </PropertyRow>
        )}
        <PropertyRow label={t("diplomacy.heaven.rival_wakes")}>
          {t("diplomacy.heaven.by_day", { day: "7" })}
        </PropertyRow>
        <PropertyRow label={t("diplomacy.heaven.war_begins")}>
          {t("diplomacy.heaven.weeks")}
        </PropertyRow>
      </Properties>
      <p className="muted">{t("diplomacy.heaven.note")}</p>
    </Frame>
  );
}

const NEEDS = {
  dlc: "diplomacy.heaven.needs.dlc",
  new: "diplomacy.heaven.needs.new",
  two: "diplomacy.heaven.needs.two",
  peace: "diplomacy.heaven.needs.peace",
  power: "diplomacy.heaven.needs.power",
  rival: "diplomacy.heaven.needs.rival",
} as const;

/** What the save lacks for one. */
function Missing({ save }: { save: WarInHeaven }) {
  const t = useT();
  return (
    <Frame actions={<CloseButton label={t("diplomacy.heaven.close")} />}>
      <p>{t("diplomacy.heaven.cannot")}</p>
      <ul className="dip-conditions">
        {conditions(save).map(({ key, met }) => (
          <li key={key} className={met ? "met" : "unmet"}>
            <span aria-label={t(met ? "diplomacy.heaven.met" : "diplomacy.heaven.unmet")}>
              {met ? "✓" : "✕"}
            </span>
            {t(NEEDS[key])}
          </li>
        ))}
      </ul>
    </Frame>
  );
}

/** Sets up a War in Heaven, or says why the save can't have one. */
export function HeavenDialog() {
  const t = useT();
  const shown = useHeavenStore((s) => s.shown);
  const read = usePage("warInHeaven", null, shown);
  if (!shown) return null;
  if (read.kind !== "ready") {
    return (
      <Frame actions={<CloseButton label={t("diplomacy.heaven.close")} />}>
        <ReadLine
          read={read}
          waiting={t("diplomacy.heaven.reading")}
          failed={(error) => t("diplomacy.pages.unreadable", { error })}
          className="muted"
          onRetry={retryPage("warInHeaven", null)}
        />
      </Frame>
    );
  }
  return canStart(read.value) ? <Setup save={read.value} /> : <Missing save={read.value} />;
}
