/** Empires and their diplomacy as the tests need them. */
import type { DiplomacyView } from "../../generated/DiplomacyView";
import type { OtherEmpire } from "../../generated/OtherEmpire";

/** An empire met and no more, with what `over` changes. */
export function otherEmpire(country: number, over: Partial<OtherEmpire> = {}): OtherEmpire {
  return {
    country,
    kind: "empire",
    level: 0,
    relations: "neutral",
    ours: { trust: 0, reasons: [] },
    theirs: { trust: 0, reasons: [] },
    pacts: [],
    rival: false,
    closed_borders: false,
    at_war: false,
    subject: false,
    ...over,
  };
}

export function diplomacyView(over: Partial<DiplomacyView> = {}): DiplomacyView {
  return { kind: "empire", empires: [], subjects: [], wars: [], ...over };
}
