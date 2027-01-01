import { Glyph } from "../Glyph";
import { useTextureFailed, useTextureUrl } from "../useTextureUrl";

const UP = <path d="M8 13.6V3M3.8 7.2 8 3l4.2 4.2" />;
const STAR = <path d="m8 1.9 1.8 3.9 4.2.5-3.1 2.9.8 4.2L8 11.3l-3.7 2.1.8-4.2L2 6.3l4.2-.5Z" />;

const NONE: readonly string[] = [];

/**
 * The picture of something a technology gives, or a sign in its place where the game's files have
 * none: an arrow for a `bonus`, a star for anything else.
 */
export function GiftIcon({
  icon,
  bonus = false,
  large = false,
}: {
  icon: string | null;
  bonus?: boolean;
  large?: boolean;
}) {
  const url = useTextureUrl(icon === null ? NONE : [icon]);
  const failed = useTextureFailed(icon ?? "");
  return (
    <span className={large ? "tech-gift large" : "tech-gift"}>
      {url ? (
        <img src={url} alt="" />
      ) : (
        (icon === null || failed) && <Glyph className="tech-mark">{bonus ? UP : STAR}</Glyph>
      )}
    </span>
  );
}
