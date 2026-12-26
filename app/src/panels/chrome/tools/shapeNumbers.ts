import { fieldShows, specFor } from "../../../lib/shapes/specs";
import type {
  Fill,
  Shape,
  ShapeField,
  ShapeFieldKey,
  ShapeKind,
  ShapeOf,
} from "../../../lib/shapes/types";

/** The number `key` holds in `shape`, for a key that kind of shape has. */
export function numberIn<K extends ShapeKind>(shape: ShapeOf<K>, key: ShapeFieldKey<K>): number {
  // Every ShapeFieldKey names a number, which TypeScript can't follow through `K`.
  return shape[key] as unknown as number;
}

/** The number fields `kind` shows with `fill`: the exact ones, or the ones in the panel's body. */
export function shapeFields<K extends ShapeKind>(
  kind: K,
  fill: Fill,
  exact: boolean,
): readonly ShapeField<ShapeOf<K>>[] {
  return specFor(kind).fields.filter(
    (f) => f.exact === exact && fieldShows(f as unknown as ShapeField<Shape>, fill),
  );
}
