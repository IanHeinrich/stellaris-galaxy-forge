import { renderToStaticMarkup } from "react-dom/server";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../../api/ipc");
vi.mock("../../api/events");
vi.mock("zustand", () => import("../../test/zustandSnapshot"));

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
    expect(labels).toContain("○ Русский app text in English");
    expect(labels).toContain("○ 简体中文 app text in English");
  });

  it("claims Stellaris's language only once its setting is read", () => {
    useLanguageStore.setState({ automatic: { language: "russian", from: "stellaris" } });
    expect(buttons(renderToStaticMarkup(choices()))[0]).toBe(
      "◉ Same as Stellaris (Русский) app text in English",
    );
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
