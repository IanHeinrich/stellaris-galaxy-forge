import type { Container, FederatedPointerEvent } from "pixi.js";
import type { MapTooltipLine } from "../../store/mapChromeStore";
import { OwnedTooltip } from "../ownedTooltip";

export interface Tip {
  title: string;
  lines: MapTooltipLine[];
}

/** The tooltip a layer's marks share: up while the pointer is on one, and gone when that mark is. */
export class HoverTips {
  private readonly tip = new OwnedTooltip();
  private target: Container | null = null;

  /** Shows what `tip` says while the pointer is on `mark`; null says nothing. */
  watch(mark: Container, tip: () => Tip | null): void {
    mark.on("pointerover", ({ global }: FederatedPointerEvent) => {
      const said = tip();
      if (!said) return;
      this.target = mark;
      this.tip.show({ x: global.x, y: global.y, ...said });
    });
    mark.on("pointerout", () => this.leave(mark));
    mark.once("destroyed", () => this.leave(mark));
  }

  /** Takes the tooltip down if it is `mark`'s. */
  leave(mark: Container): void {
    if (this.target !== mark) return;
    this.target = null;
    this.tip.hide();
  }
}
