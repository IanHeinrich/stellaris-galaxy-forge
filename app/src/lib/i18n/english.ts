import chrome from "../../locales/en/chrome.json";
import common from "../../locales/en/common.json";

/**
 * Every English message by key. An area file under `locales/en` is spread in here, because a
 * typed key needs a static import; a test fails on a file left out.
 */
export const ENGLISH = { ...chrome, ...common };

/** A key the English files hold, so a misspelt or missing key fails to compile. */
export type MessageKey = keyof typeof ENGLISH;
