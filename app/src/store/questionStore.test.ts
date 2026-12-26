import { beforeEach, describe, expect, it, vi } from "vitest";
import { questions } from "../test/questions";
import { ask, askToGoOn, useQuestionStore, type Question } from "./questionStore";

const WAYS: Question<"left" | "right"> = {
  title: "Which way?",
  text: ["Both go on."],
  answers: [
    { answer: "left", label: "Go left" },
    { answer: "right", label: "Go right" },
  ],
};

const up = () => useQuestionStore.getState().asked?.question ?? null;

beforeEach(() => {
  questions.mockReset();
  useQuestionStore.setState({ asked: null });
});

describe("a question", () => {
  it.each(["left", null] as const)("resolves %s once, and goes", async (reply) => {
    const settled = vi.fn();
    const asking = ask(WAYS).then(settled);
    expect(up()).toBe(WAYS);

    useQuestionStore.getState().answer(reply);
    useQuestionStore.getState().answer("right");
    await asking;

    expect(settled).toHaveBeenCalledExactlyOnceWith(reply);
    expect(up()).toBeNull();
  });

  it("asked while another is up cancels, and leaves the first one up", async () => {
    const first = ask(WAYS);
    const send = vi.fn(async () => true);
    expect(await askToGoOn({ title: "Delete it?", text: [] }, "Delete it", send)).toBe(false);
    expect(send).not.toHaveBeenCalled();
    expect(up()).toBe(WAYS);
    useQuestionStore.getState().answer("right");
    expect(await first).toBe("right");
  });

  it("about the document cancels when that goes, and one about the app stays", async () => {
    const document = ask(WAYS);
    useQuestionStore.getState().forgetDocument();
    expect(await document).toBeNull();

    const app = ask(WAYS, "app");
    useQuestionStore.getState().forgetDocument();
    expect(up()).toBe(WAYS);
    useQuestionStore.getState().answer("left");
    expect(await app).toBe("left");
  });
});
