import type { ReactNode } from "react";
import "./chrome.css";

/** One row under the top bar: `text`, what stands beside it, and its buttons at the far end. */
export function NoticeBar({
  role,
  text,
  aside,
  children,
}: {
  role: "alert" | "status";
  text: string;
  aside?: ReactNode;
  children: ReactNode;
}) {
  return (
    <div className="notice-bar" role={role}>
      <span>{text}</span>
      {aside}
      <span className="spacer" />
      {children}
    </div>
  );
}
