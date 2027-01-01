import type { ReactNode } from "react";
import { PageHead } from "./PageHead";

/** A page that is one part of an empire's, with `sub` under its title and its rows as an edit block's. */
export function PartPage({
  title,
  sub,
  children,
}: {
  title: string;
  sub?: string;
  children: ReactNode;
}) {
  return (
    <>
      <PageHead name={title} sub={sub} />
      <div className="edit-grid">{children}</div>
    </>
  );
}
