import { renderToStaticMarkup } from "react-dom/server";
import { beforeEach, expect, it, vi } from "vitest";

vi.mock("zustand", () => import("../../test/zustandSnapshot"));

import { ask, useQuestionStore } from "../../store/questionStore";
import { buttonIn, buttons, elements, escaped, shown } from "../../test/elements";
import { questions } from "../../test/questions";
import { ESCAPE } from "../keys";
import { AskedDialog } from "../overlays/AskedDialog";
import { QuestionDialog } from "./QuestionDialog";

const html = () => renderToStaticMarkup(<AskedDialog />);

/** The buttons of `markup` whose tag matches `attribute`. */
const marked = (markup: string, attribute: string) =>
  buttons(
    (markup.match(/<button[^>]*>.*?<\/button>/g) ?? [])
      .filter((b) => b.includes(attribute))
      .join(""),
  );

const leaving = () =>
  ask({
    title: "Save your changes to a.sav?",
    text: ["Changes you don't save are lost."],
    answers: [
      { answer: "discard", label: "Don't save" },
      { answer: "save", label: "Save" },
    ],
  });

beforeEach(() => {
  questions.mockReset();
  useQuestionStore.setState({ asked: null });
});

it("puts Cancel first with the focus on it, and one yellow button last", () => {
  expect(html()).toBe("");
  void leaving();
  expect(shown(html())).toBe(
    "Save your changes to a.sav? Changes you don't save are lost. Cancel Don't save Save",
  );
  expect(marked(html(), "autofocus")).toEqual(["Cancel"]);
  expect(marked(html(), "primary")).toEqual(["Save"]);
});

it.each([
  ["Cancel", null],
  ["Don't save", "discard"],
  ["Save", "save"],
])("%s answers %s", async (label, answer) => {
  const asking = leaving();
  buttonIn(<AskedDialog />, escaped(label))!.props.onClick();
  expect(await asking).toBe(answer);
  expect(html()).toBe("");
});

it("Escape cancels", async () => {
  const asking = leaving();
  for (const { props } of elements(<AskedDialog />))
    (props as { onKeyDown?: (e: object) => void }).onKeyDown?.({
      key: ESCAPE,
      preventDefault: vi.fn(),
      stopPropagation: vi.fn(),
    });
  expect(await asking).toBeNull();
});

it("a notice with nothing to cancel has its one button, focused and yellow", () => {
  const notice = renderToStaticMarkup(
    <QuestionDialog
      title="This edit is turned off"
      cancel={null}
      focus="last"
      onCancel={() => undefined}
      answers={[{ label: "OK", onPick: () => undefined }]}
    />,
  );
  expect(buttons(notice)).toEqual(["OK"]);
  expect(marked(notice, "autofocus")).toEqual(["OK"]);
  expect(marked(notice, "primary")).toEqual(["OK"]);
});
