import { Component, type ErrorInfo, type ReactNode } from "react";
import { errorText } from "../api/appErrors";
import { logAppError } from "../api/invoke";
import { useT } from "../store/languageStore";
import { useProblemReportStore } from "../store/problemReportStore";
import "./panels.css";

interface BoundaryProps {
  /** What stands in the children's place once drawing them failed; `retry` mounts them anew. */
  fallback: (retry: () => void) => ReactNode;
  onFail?: () => void;
  /** Children that failed are mounted anew when this changes. */
  resetKey?: unknown;
  children: ReactNode;
}

/** Keeps an error thrown while its children are drawn from taking the rest of the app with it. */
export class Boundary extends Component<BoundaryProps, { failed: boolean }> {
  override state = { failed: false };

  static getDerivedStateFromError(): { failed: boolean } {
    return { failed: true };
  }

  override componentDidCatch(error: unknown, { componentStack }: ErrorInfo): void {
    logAppError(`${errorText(error)}\n${componentStack ?? ""}`.trimEnd());
    this.props.onFail?.();
  }

  override componentDidUpdate(before: BoundaryProps, { failed }: { failed: boolean }): void {
    // Only children that had failed before this change, or ones that fail on it would try twice.
    if (failed && this.state.failed && before.resetKey !== this.props.resetKey) this.retry();
  }

  readonly retry = (): void => this.setState({ failed: false });

  override render(): ReactNode {
    return this.state.failed ? this.props.fallback(this.retry) : this.props.children;
  }
}

/** Where a failed area's message stands: `bar` is part of the top bar, and `row` a whole row of the window. */
export type AreaPlace = "map" | "map-top" | "bar" | "row" | "rail" | "dock" | "panel";

/** One main area of the window: when it fails, a message with a way to try again takes its place. */
export function AreaBoundary({
  place,
  resetKey,
  children,
}: {
  place: AreaPlace;
  resetKey?: unknown;
  children: ReactNode;
}) {
  return (
    <Boundary
      resetKey={resetKey}
      fallback={(retry) => <AreaFailed place={place} onRetry={retry} />}
    >
      {children}
    </Boundary>
  );
}

/** What stands in a failed area's place. */
export function AreaFailed({ place, onRetry }: { place: AreaPlace; onRetry: () => void }) {
  const t = useT();
  const openReport = useProblemReportStore((s) => s.openReport);
  return (
    <div className={`area-failed at-${place}`} role="alert">
      <span>{t("chrome.crash.area")}</span>
      <button type="button" onClick={onRetry}>
        {t("chrome.crash.try_again")}
      </button>
      <button type="button" className="link" onClick={() => void openReport()}>
        {t("chrome.report.open")}
      </button>
    </div>
  );
}
