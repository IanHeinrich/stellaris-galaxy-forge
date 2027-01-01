import { useTextureUrl } from "../useTextureUrl";

const NONE: readonly string[] = [];

/** The game's picture of a category such as Voidcraft, and nothing where a mod gives it none. */
export function CategoryIcon({ icon }: { icon: string | null }) {
  const url = useTextureUrl(icon === null ? NONE : [icon]);
  return url ? <img className="tech-category" src={url} alt="" /> : null;
}
