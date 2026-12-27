import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../../lib/visual/textures", async (importOriginal) => {
  const actual = await importOriginal<typeof import("../../lib/visual/textures")>();
  return { ...actual, clearTextures: vi.fn() };
});

import { entityName, templateKey, templateName } from "../../lib/names";
import { armGameData, releaseGameData, RIHINAR } from "../gameDataFixture";
import { useGameDataStore } from "../gameDataStore";
import { mockedIpc } from "../../test/ipc";
import { flush } from "../../test/flush";
import { until } from "../../test/wait";

const data = () => useGameDataStore.getState();
const SWARM = "dyson_swarm_2";

/** Answers every name, template and text as the game data read in `language` words it. */
function speak(language: string, missing: readonly string[] = []): void {
  const word = (key: string) => `${key} (${language})`;
  const found = (keys: string[]) =>
    Object.fromEntries(keys.filter((k) => !missing.includes(k)).map((k) => [k, word(k)]));
  mockedIpc.getNames.mockImplementation(async (keys) => found(keys));
  mockedIpc.getGameTexts.mockImplementation(async (keys) => found(keys));
  mockedIpc.resolveNames.mockImplementation(async (names) => names.map((n) => word(n.key)));
}

/** What a page shows of a name, a templated name and a text. */
const shown = () => [data().names.get(SWARM), templateName(RIHINAR), data().texts.get(SWARM)];

const wordsIn = (language: string) => [
  `${SWARM} (${language})`,
  `%ADJECTIVE% (${language})`,
  `${SWARM} (${language})`,
];

beforeEach(async () => {
  armGameData();
  speak("english");
  await data().load();
  await data().fetchNames([SWARM]);
  await data().resolveNames([RIHINAR.name]);
  await data().fetchTexts([SWARM]);
  expect(shown()).toEqual(wordsIn("english"));
});
afterEach(releaseGameData);

describe("a name whose text couldn't be read", () => {
  const format = {
    key: "PLANET_NAME_FORMAT",
    literal: false,
    variables: [{ name: "NUMERAL", value: { key: "III", literal: true, variables: [] } }],
  };
  const fleet = { id: 12, name: format, name_key: format.key };

  it("is a fleet's kind and id once the read fails, and its name once another lands", async () => {
    const calls = () => mockedIpc.resolveNames.mock.calls.length;
    const before = calls();
    mockedIpc.resolveNames.mockRejectedValue(new Error("the app is closing"));
    // As a page draws it: each time the names it reads change.
    const seen: string[] = [entityName("fleet", fleet)];
    const stop = useGameDataStore.subscribe((now, was) => {
      if (now.names !== was.names) seen.push(entityName("fleet", fleet));
    });
    await until(() => expect(seen).toEqual(["", "fleet #12"]));
    // It was asked for again as it was drawn, and that failure draws nothing.
    await until(() => expect(calls()).toBe(before + 2));
    await flush();
    expect(calls()).toBe(before + 2);
    expect(seen).toEqual(["", "fleet #12"]);

    speak("english");
    expect(entityName("fleet", fleet)).toBe("fleet #12");
    await until(() => expect(seen).toEqual(["", "fleet #12", "PLANET_NAME_FORMAT (english)"]));
    stop();
  });

  it("doesn't keep the names asked for after it from being read", async () => {
    const names = Array.from({ length: 501 }, (_, n) => ({
      key: `EMPIRE_${n}`,
      literal: false,
      variables: [],
    }));
    mockedIpc.resolveNames.mockRejectedValueOnce(new Error("too many"));
    await data().resolveNames(names);
    expect(data().names.has("EMPIRE_0")).toBe(false);
    expect(data().names.get(templateKey(names[500]))).toBe("EMPIRE_500 (english)");
  });
});

describe("the names shown while the game data is read again", () => {
  it("stay as they are until the new ones are here, which nothing has to ask for", async () => {
    const seen = new Set<string>();
    const stop = useGameDataStore.subscribe(() => shown().forEach((name) => seen.add(`${name}`)));
    speak("german");
    await data().load();
    await until(() => expect(shown()).toEqual(wordsIn("german")));
    stop();
    expect(seen).toEqual(new Set([...wordsIn("english"), ...wordsIn("german")]));
  });

  it("go once the game data read last has none for them", async () => {
    speak("german", [SWARM]);
    await data().load();
    await until(() => expect(data().names.has(SWARM)).toBe(false));
    await until(() => expect(data().texts.get(SWARM)).toBe(""));
  });

  it("go with the game data", async () => {
    await data().unload();
    expect(data().names.has(SWARM)).toBe(false);
    expect(data().names.has(templateKey(RIHINAR.name))).toBe(false);
    expect(data().texts.size).toBe(0);
  });

  it("are read for a page opened meanwhile from the game data there is", async () => {
    let land: () => void = () => undefined;
    const load = mockedIpc.loadGameData.getMockImplementation()!;
    mockedIpc.loadGameData.mockImplementationOnce(async (...args) => {
      await new Promise<void>((resolve) => (land = resolve));
      return load(...args);
    });
    const loading = data().load();
    await until(() => expect(mockedIpc.loadGameData).toHaveBeenCalledTimes(2));
    await data().fetchNames(["gateway_final"]);
    expect(data().names.get("gateway_final")).toBe("gateway_final (english)");
    land();
    await loading;
  });
});
