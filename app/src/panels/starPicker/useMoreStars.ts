import { useCallback, useEffect, useMemo, useRef } from "react";
import { useGameDataStore } from "../../store/gameDataStore";
import { useT } from "../../store/app/languageStore";
import {
  useStarPickerStore,
  type StarOffer,
  type StarPicking,
} from "../../store/pickers/starPickerStore";
import type { IconPickerItem } from "../IconPicker";
import { useSingleStarClasses } from "../useSingleStarClasses";

/** The key of the row that opens the star picker: never a star's key. */
const MORE_STARS = "__more_stars__";

/** Opens the star picker for the caller, and closes it again if the caller goes while it is open. */
export function useOpenStarPicker(): (picking: StarPicking, highlighted?: string | null) => void {
  const open = useStarPickerStore((s) => s.open);
  const mine = useRef<StarPicking | null>(null);
  useEffect(
    () => () => {
      const { picking, close } = useStarPickerStore.getState();
      if (picking !== null && picking === mine.current) close();
    },
    [],
  );
  return useCallback(
    (picking, highlighted) => {
      mine.current = picking;
      open(picking, highlighted);
    },
    [open],
  );
}

/**
 * Whether a star, by its key in an offer of `kind`, is one the short lists show: a class of the
 * base game a galaxy rolls, and a single star where a new system or a body takes it.
 */
export function useRegularStar(kind: StarOffer["kind"]): (key: string) => boolean {
  const classes = useGameDataStore((s) => s.starClasses);
  const singles = useSingleStarClasses();
  const views = kind === "types" ? singles : classes;
  return useCallback(
    (key) => {
      const view = views.get(key);
      if (view?.regular !== true) return false;
      return kind === "classes" || kind === "sets" || view.planet_keys.length === 1;
    },
    [views, kind],
  );
}

/**
 * A star field's rows cut to the regular stars and `current`, with More stars… last, which opens
 * the star picker on `offer`. Rows with no regular star among them stay as they are. `onPick`
 * hears the star picked from either, as the field stands by then: what it edits can change while
 * the picker is open. `use` names what the star is for in the picker.
 */
export function useShortStarItems(
  items: readonly IconPickerItem[],
  current: string | null,
  offer: StarOffer,
  onPick: (key: string) => void,
  use?: string,
): { items: readonly IconPickerItem[]; onPick: (key: string) => void } {
  const t = useT();
  const regular = useRegularStar(offer.kind);
  const openPicker = useOpenStarPicker();
  const latest = useRef(onPick);
  useEffect(() => {
    latest.current = onPick;
  });
  const { stars, short } = useMemo(() => {
    const all = items.filter((item) => item.onSelect === undefined);
    return { stars: all, short: all.filter((s) => regular(s.key) || s.key === current) };
  }, [items, regular, current]);
  const more = stars.length - short.length;
  if (more === 0 || !stars.some((star) => regular(star.key))) return { items, onPick };
  return {
    items: [
      ...short,
      { key: MORE_STARS, label: t("fields.star_picker.more", { count: more }), always: true },
    ],
    onPick: (key) => {
      if (key !== MORE_STARS) return onPick(key);
      const pickLatest = (star: string) => latest.current(star);
      openPicker({ kind: "one", offer, onPick: pickLatest, use }, current);
    },
  };
}
