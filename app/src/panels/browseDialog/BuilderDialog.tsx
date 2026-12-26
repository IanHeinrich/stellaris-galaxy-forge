import type { ReactNode } from "react";
import { WindowFrame } from "./WindowFrame";

/**
 * A window that builds one thing: every choice down the left and what they make on the right,
 * filling the map. The choices take as many columns as they have room for, down to one, and scroll
 * where they are taller than the window; the result stays in view. `foot` is a `WindowFoot`, whose
 * action Enter presses too.
 */
export function BuilderDialog({
  title,
  className,
  onClose,
  onSubmit,
  choices,
  result,
  foot,
}: {
  title: string;
  /** A class of the caller's own beside the window's. */
  className?: string;
  onClose: () => void;
  onSubmit: () => void;
  /** Each choice in a `BuilderChoice`. */
  choices: ReactNode;
  result: ReactNode;
  foot: ReactNode;
}) {
  return (
    <WindowFrame
      title={title}
      className={className}
      place={{ kind: "fill" }}
      onClose={onClose}
      keyboard={{ kind: "form", onSubmit }}
      foot={foot}
    >
      <div className="builder-cols">
        <div className="builder-choices">
          <div className="builder-flow">{choices}</div>
        </div>
        <div className="builder-result">{result}</div>
      </div>
    </WindowFrame>
  );
}

/** One of a builder's choices under its heading, kept whole in one column. */
export function BuilderChoice({ heading, children }: { heading: string; children: ReactNode }) {
  return (
    <section className="builder-choice">
      <h2>{heading}</h2>
      {children}
    </section>
  );
}
