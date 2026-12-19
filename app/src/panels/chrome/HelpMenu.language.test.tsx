import { renderToStaticMarkup } from "react-dom/server";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../../api/ipc");
vi.mock("../../api/events");
vi.mock("zustand", () => import("../../test/zustandSnapshot"));
// Every language has app text, so Russian stands in for one that has none yet.
vi.mock("../../lib/i18n/catalogue", async (original) => {
  const real = await original<typeof import("../../lib/i18n/catalogue")>();
  return { ...real, hasAppText: (tag: string) => tag !== "ru" && real.hasAppText(tag) };
});

import { useLanguageStore } from "../../store/languageStore";
import { buttons, menuItem } from "../../test/elements";
import { stubPrefs } from "../../test/prefs";
import { until } from "../../test/wait";
import { HelpMenuItems, LanguageChoices } from "./HelpMenu";

const dismiss = vi.fn<() => void>();
const choices = () => <LanguageChoices dismiss={dismiss} />;

beforeEach(() => {
  stubPrefs();
  useLanguageStore.getState().choose(null);
});
afterEach(() => useLanguageStore.getState().choose(null));

describe("the Help menu's language", () => {
  it("names the language in use, under its own heading", () => {
    const markup = renderToStaticMarkup(<HelpMenuItems dismiss={dismiss} />);
    expect(markup).toContain(">Language<");
    expect(buttons(markup)).toContain("English ▾");
  });

  it("lists following Stellaris first, then every language in its own name", () => {
    const labels = buttons(renderToStaticMarkup(choices()));
    expect(labels[0]).toBe("◉ Same as the system (English)");
    expect(labels).toContain("○ English");
    expect(labels).toContain("○ Русский");
    expect(labels).toContain("○ 简体中文");
    expect(labels).toContain("○ Português do Brasil");
  });

  it("says under the list when the language in use has no app text", () => {
    expect(renderToStaticMarkup(choices())).not.toContain("stay in English");
    useLanguageStore.getState().choose("russian");
    expect(renderToStaticMarkup(choices())).toContain(
      "Names from the game show in Русский. Menus and messages stay in English.",
    );
  });

  it("claims Stellaris's language only once its setting is read", () => {
    useLanguageStore.setState({ automatic: { language: "russian", from: "stellaris" } });
    expect(buttons(renderToStaticMarkup(choices()))[0]).toBe("◉ Same as Stellaris (Русский)");
    useLanguageStore.setState({ automatic: { language: "english", from: "default" } });
    expect(buttons(renderToStaticMarkup(choices()))[0]).toBe("◉ Automatic (English)");
  });

  it("marks the pick, and a pick follows Stellaris no longer", async () => {
    expect(renderToStaticMarkup(menuItem(choices(), "Same as the system (English)"))).toContain(
      'aria-pressed="true"',
    );
    menuItem(choices(), "Deutsch").props.onClick();
    await until(() => expect(useLanguageStore.getState().pick).toBe("german"));
    expect(useLanguageStore.getState().language).toBe("german");
    expect(renderToStaticMarkup(menuItem(choices(), "Deutsch"))).toContain('aria-pressed="true"');
    expect(dismiss).not.toHaveBeenCalled();
  });
});
