/** The words for how likely a technology is to be among an empire's next research options. */
import type { ChanceReason } from "../../generated/ChanceReason";
import type { TechnologyChance } from "../../generated/TechnologyChance";
import { t, type MessageKey } from "../i18n";

const WORDS: Record<Exclude<TechnologyChance["kind"], "about" | "between">, MessageKey> = {
  very_unlikely: "technologies.chance.very_unlikely",
  unlikely: "technologies.chance.unlikely",
  some_chance: "technologies.chance.some_chance",
  likely: "technologies.chance.likely",
  unread: "technologies.chance.unread",
};

export function chanceText(chance: TechnologyChance): string {
  if (chance.kind === "about") return t("technologies.chance.about", { percent: chance.percent });
  if (chance.kind === "between" && chance.least === 0) {
    return t("technologies.chance.up_to", { most: chance.most });
  }
  if (chance.kind === "between") {
    return t("technologies.chance.between", { least: chance.least, most: chance.most });
  }
  return t(WORDS[chance.kind]);
}

/** What of the empire makes a technology more or less likely. */
export function reasonText({ more, with: having, name }: ChanceReason): string {
  if (more) {
    return t(having ? "technologies.chance.more_with" : "technologies.chance.more_without", {
      name,
    });
  }
  return t(having ? "technologies.chance.less_with" : "technologies.chance.less_without", { name });
}
