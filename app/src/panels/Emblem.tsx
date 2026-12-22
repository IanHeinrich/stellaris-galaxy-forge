import { useTextureUrl } from "./useTextureUrl";
import "./panels.css";

/** The empire's emblem once game data has drawn it, its map colour until then. */
export function Emblem({ flagKey, color }: { flagKey: string | null; color: string }) {
  const url = useTextureUrl(flagKey === null ? [] : [flagKey]);
  if (url === undefined) return <span className="swatch" style={{ background: color }} />;
  return <img className="emblem" src={url} alt="" />;
}
