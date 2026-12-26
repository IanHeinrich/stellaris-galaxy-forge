import { useMemo, type DependencyList } from "react";
import { create } from "zustand";
import * as ipc from "../../api/ipc";
import { formatLocale, showText, shownLocale, t } from "../../lib/i18n/index";
import { ENGLISH_TAG, hasAppText, loadCatalogue } from "../../lib/i18n/catalogue";
import {
  chooseLanguage,
  isLanguagePick,
  type AutomaticLanguage,
  type ChosenLanguage,
  type LanguagePick,
} from "../../lib/i18n/languages";
import { setHanFont } from "../../lib/visual/hanFont";
import { PREF_KEYS } from "./prefKeys";
import { prefField } from "./prefs";
import { latest } from "../reads";

export interface LanguageState {
  /** The language the player picked; null to follow Stellaris. */
  pick: LanguagePick | null;
  /** The language Stellaris is set to, as a localisation folder; null until read, or when unset. */
  stellaris: string | null;
  /** The localisation folder game names are read from. */
  language: string;
  /** The language followed without a pick: Stellaris's, else the system's, else English. */
  automatic: AutomaticLanguage;
  /** The locale whose text the app shows now. */
  text: string;

  /** Takes `pick` as the player's language and remembers it; null follows Stellaris again. */
  choose(pick: LanguagePick | null): void;
  /**
   * Reads the language Stellaris is set to, for the install and user folder given or the ones the
   * command finds; resolves to the language game names follow.
   */
  readStellaris(installPath?: string, userDir?: string): Promise<string>;
}

function isPickOrNull(value: unknown): value is LanguagePick | null {
  return value === null || isLanguagePick(value);
}

const PICK = prefField<LanguagePick | null>(PREF_KEYS.language, null, isPickOrNull);

/** The languages the system lists, most wanted first. */
function systemLanguages(): readonly string[] {
  if (typeof navigator === "undefined") return [];
  return navigator.languages?.length ? navigator.languages : [navigator.language];
}

function chosen(pick: LanguagePick | null, stellaris: string | null): ChosenLanguage {
  return chooseLanguage(pick, stellaris, systemLanguages(), hasAppText);
}

const stellarisReads = latest();
const textLoads = latest();
/** The locale whose text was last asked for, shown or on its way. */
let wanted = ENGLISH_TAG;

/** Shows the locale `tag`'s text once its translation is read; a later ask drops this one. */
async function show(tag: string): Promise<void> {
  if (tag === wanted) return;
  wanted = tag;
  const mine = textLoads.next();
  let catalogue;
  try {
    catalogue = await loadCatalogue(tag);
  } catch {
    if (textLoads.is(mine)) wanted = shownLocale();
    return;
  }
  if (!textLoads.is(mine)) return;
  showText(tag, catalogue);
  if (typeof document !== "undefined") document.documentElement.lang = formatLocale();
  useLanguageStore.setState({ text: tag });
}

const initial = chosen(PICK.read(), null);

export const useLanguageStore = create<LanguageState>((set, get) => {
  /** Takes the pick and Stellaris's setting as they now stand, and shows the text they choose. */
  function settle(patch: Pick<LanguageState, "pick" | "stellaris">): void {
    const { language, text, automatic } = chosen(patch.pick, patch.stellaris);
    set({ ...patch, language, automatic });
    void setHanFont(language);
    void show(text);
  }

  return {
    pick: PICK.read(),
    stellaris: null,
    language: initial.language,
    automatic: initial.automatic,
    text: ENGLISH_TAG,

    choose(pick) {
      PICK.save(pick);
      settle({ pick, stellaris: get().stellaris });
    },

    async readStellaris(installPath, userDir) {
      const mine = stellarisReads.next();
      let stellaris: string | null;
      try {
        stellaris = (await ipc.stellarisLanguage(installPath, userDir)) ?? null;
      } catch {
        stellaris = null;
      }
      if (stellarisReads.is(mine)) settle({ pick: get().pick, stellaris });
      return get().language;
    },
  };
});

void setHanFont(initial.language);
void show(initial.text);

/**
 * `t`, for a component: reading it through this hook draws the component again when the
 * language changes.
 */
export function useT(): typeof t {
  useLanguageStore((s) => s.text);
  return t;
}

/**
 * `useMemo` for a result that holds text: made again when the language changes as well as when
 * `deps` do. The lint checks `deps` as it does a `useMemo`'s.
 */
export function useTextMemo<T>(make: () => T, deps: DependencyList): T {
  const text = useLanguageStore((s) => s.text);
  // eslint-disable-next-line react-hooks/exhaustive-deps, react-hooks/use-memo -- `deps` are checked at the call
  return useMemo(make, [...deps, text]);
}
