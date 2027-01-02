/**
 * Scrolls `part` to the top of `pane`, and again as what is above it loads and pushes it down,
 * until the player scrolls, clicks or presses a key there. Returns the stop.
 */
export function keepInView(pane: Element, part: Element): () => void {
  const align = () => {
    pane.scrollTop += part.getBoundingClientRect().top - pane.getBoundingClientRect().top;
  };
  const sizes = new ResizeObserver(align);
  const watch = () => {
    for (const child of pane.children) sizes.observe(child);
  };
  const added = new MutationObserver(() => {
    watch();
    align();
  });
  const events = ["wheel", "pointerdown", "keydown"];
  const stop = () => {
    sizes.disconnect();
    added.disconnect();
    for (const event of events) pane.removeEventListener(event, stop);
  };
  for (const event of events) pane.addEventListener(event, stop);
  added.observe(pane, { childList: true });
  watch();
  align();
  return stop;
}
