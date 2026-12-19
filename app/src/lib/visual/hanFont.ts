/**
 * The typeface for Japanese and Korean text. Chinese, Japanese and Korean share characters that
 * each writes differently, and the app's font lists name Chinese faces, so `HAN_FAMILY` stands
 * before those and holds the system's own face for the language names are read in.
 */

/** Named in `--font-ui` and the map's font lists. */
export const HAN_FAMILY = "Galaxy Forge Han";

/** The faces of Windows, macOS and Linux, by the game's localisation folder. */
const FACES: Readonly<Record<string, readonly string[]>> = {
  japanese: [
    "Yu Gothic UI Regular",
    "YuGothicUI-Regular",
    "Meiryo",
    "Hiragino Sans W3",
    "HiraginoSans-W3",
    "Noto Sans CJK JP",
    "NotoSansCJKjp-Regular",
  ],
  korean: [
    "Malgun Gothic",
    "MalgunGothic",
    "Apple SD Gothic Neo Regular",
    "AppleSDGothicNeo-Regular",
    "Noto Sans CJK KR",
    "NotoSansCJKkr-Regular",
  ],
};

let shown: string | null = null;
let face: FontFace | null = null;

/** Puts the face for names in `folder`'s language behind `HAN_FAMILY`, or none for the rest. */
export async function setHanFont(folder: string): Promise<void> {
  if (folder === shown || typeof FontFace === "undefined" || typeof document === "undefined") {
    return;
  }
  shown = folder;
  if (face) document.fonts.delete(face);
  face = null;
  const names = FACES[folder];
  if (names === undefined) return;
  const next = new FontFace(HAN_FAMILY, names.map((name) => `local("${name}")`).join(", "));
  try {
    await next.load();
  } catch {
    return;
  }
  if (folder !== shown) return;
  face = next;
  document.fonts.add(next);
}
