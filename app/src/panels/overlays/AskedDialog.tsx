import { useQuestionStore } from "../../store/questionStore";
import { QuestionDialog, QuestionText } from "../dialogs/QuestionDialog";

/** The question `ask` has up. */
export function AskedDialog() {
  const asked = useQuestionStore((s) => s.asked);
  const answer = useQuestionStore((s) => s.answer);
  if (asked === null) return null;
  const { title, text, cancel, answers } = asked.question;
  return (
    <QuestionDialog
      title={title}
      cancel={cancel}
      onCancel={() => answer(null)}
      focus={cancel === null ? "last" : "cancel"}
      answers={answers.map((way) => ({ label: way.label, onPick: () => answer(way.answer) }))}
    >
      <QuestionText text={text} />
    </QuestionDialog>
  );
}
