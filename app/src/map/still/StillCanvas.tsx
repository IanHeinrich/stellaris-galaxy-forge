import { useEffect, useRef } from "react";
import { errorText } from "../../api/errors";
import { logAppError } from "../../api/invoke";
import type { StillMount } from "./stillRenderer";

const logged = (error: unknown) => logAppError(errorText(error));

/**
 * A canvas that shows `subject` as `mount` draws it, at the size its class gives it. The last still
 * stays until the next is drawn, and the canvas is empty while there is no subject. One that can't
 * be drawn is logged and leaves the window around it as it is.
 */
export function StillCanvas<T>({
  subject,
  mount,
  className,
  label,
}: {
  subject: T | null;
  /** The same function on every render, as `keptMount` makes it. */
  mount: () => Promise<StillMount<T>>;
  className: string;
  /** What the still shows, to a screen reader. */
  label: string;
}) {
  const ref = useRef<HTMLCanvasElement>(null);

  useEffect(() => {
    const canvas = ref.current;
    if (canvas === null) return;
    if (subject === null) {
      canvas.getContext("2d")?.clearRect(0, 0, canvas.width, canvas.height);
      return;
    }
    let stale = false;
    const draw = async () => {
      const still = await mount();
      if (!stale) {
        still.show(subject, { canvas, width: canvas.clientWidth, height: canvas.clientHeight });
      }
    };
    // It calls back once as it starts to watch, which is the first drawing.
    const sized = new ResizeObserver(() => void draw().catch(logged));
    sized.observe(canvas);
    return () => {
      stale = true;
      sized.disconnect();
    };
  }, [subject, mount]);

  useEffect(() => {
    const canvas = ref.current;
    return () => {
      if (canvas !== null) void mount().then((still) => still.leave(canvas), logged);
    };
  }, [mount]);

  return <canvas ref={ref} className={className} role="img" aria-label={label} />;
}
