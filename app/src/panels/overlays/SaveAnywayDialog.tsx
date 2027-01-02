import { useFileSessionStore } from "../../store/fileSessionStore";
import { useT } from "../../store/app/languageStore";
import { QuestionDialog, QuestionText } from "../dialogs/QuestionDialog";

/** What a save or a restore asks before it writes, and the choice to go on or cancel. */
export function SaveAnywayDialog() {
  const t = useT();
  const prompt = useFileSessionStore((s) => s.saveAnywayPrompt);
  const answer = useFileSessionStore((s) => s.answerSaveAnyway);
  if (prompt === null) return null;
  const { title, question, more = [], args, ok, focus } = prompt;

  return (
    <QuestionDialog
      title={t(title, args)}
      onCancel={() => answer(false)}
      answers={[{ label: t(ok), onPick: () => answer(true) }]}
      focus={focus === "ok" ? "last" : "cancel"}
    >
      <QuestionText text={[question, ...more].map((key) => t(key, args))} />
    </QuestionDialog>
  );
}
