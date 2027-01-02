import chrome from "../../locales/en/chrome.json";
import common from "../../locales/en/common.json";
import counts from "../../locales/en/counts.json";
import prepare from "../../locales/en/prepare.json";
import issues from "../../locales/en/issues.json";
import details from "../../locales/en/details.json";
import shapes from "../../locales/en/shapes.json";
import tools from "../../locales/en/tools.json";
import megastructures from "../../locales/en/megastructures.json";
import edits from "../../locales/en/edits.json";
import system from "../../locales/en/system.json";
import galaxy from "../../locales/en/galaxy.json";
import flags from "../../locales/en/flags.json";
import entity from "../../locales/en/entity.json";
import selection from "../../locales/en/selection.json";
import inspector from "../../locales/en/inspector.json";
import file from "../../locales/en/file.json";
import browser from "../../locales/en/browser.json";
import overlays from "../../locales/en/overlays.json";
import fields from "../../locales/en/fields.json";
import map from "../../locales/en/map.json";
import status from "../../locales/en/status.json";
import core from "../../locales/en/core.json";
import errors from "../../locales/en/errors.json";
import ops from "../../locales/en/ops.json";
import diplomacy from "../../locales/en/diplomacy.json";
import technologies from "../../locales/en/technologies.json";
import validation from "../../locales/en/validation.json";

/**
 * Every English message by key. An area file under `locales/en` is spread in here, because a
 * typed key needs a static import; a test fails on a file left out.
 */
export const ENGLISH = {
  ...chrome,
  ...common,
  ...counts,
  ...prepare,
  ...issues,
  ...details,
  ...shapes,
  ...tools,
  ...megastructures,
  ...edits,
  ...system,
  ...galaxy,
  ...flags,
  ...entity,
  ...selection,
  ...inspector,
  ...file,
  ...browser,
  ...overlays,
  ...fields,
  ...map,
  ...status,
  ...core,
  ...errors,
  ...ops,
  ...diplomacy,
  ...technologies,
  ...validation,
};

/** A key the English files hold, so a misspelt or missing key fails to compile. */
export type MessageKey = keyof typeof ENGLISH;
