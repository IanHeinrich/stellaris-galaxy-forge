import type { ComponentProps } from "react";
import { useT } from "../../../../store/app/languageStore";
import { Empty } from "../../parts";
import { TraitRow } from "./TraitRow";

/** The traits of a leader or a species, each with what `rowOf` says of it. */
export function TraitList({
  traits,
  rowOf,
}: {
  traits: readonly string[];
  rowOf(trait: string): Omit<ComponentProps<typeof TraitRow>, "trait">;
}) {
  const t = useT();
  if (traits.length === 0) return <Empty>{t("entity.leader.no_traits")}</Empty>;
  return traits.map((trait, i) => (
    <TraitRow key={`${trait}-${i}`} trait={trait} {...rowOf(trait)} />
  ));
}
