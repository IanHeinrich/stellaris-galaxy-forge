import type { ReactNode } from "react";

/** One titled block of the details pane. */
export function Block({ title, children }: { title: string; children: ReactNode }) {
  return (
    <section className="od-block">
      <h3>{title}</h3>
      {children}
    </section>
  );
}

export function Warning({ children }: { children: ReactNode }) {
  return <p className="od-warn">{children}</p>;
}
