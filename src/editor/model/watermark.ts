// Place du filigrane : même règle que `src-tauri/src/watermark.rs`.
import type { Box } from "./document.ts";

/** En bas à droite de `area` ; `ratio` : largeur du filigrane rapportée à sa hauteur. */
export function watermarkBox(area: Box, ratio: number): Box {
  let height = Math.min(72, Math.max(20, Math.round(Math.min(area.width, area.height) * 0.06)));
  let width = Math.round(height * ratio);
  // Sur une image étroite, il ne doit pas la couvrir.
  if (width > area.width * 0.6) {
    width = Math.round(area.width * 0.6);
    height = Math.round(width / ratio);
  }
  const margin = Math.round(height * 0.4);
  return { x: area.x + Math.max(0, area.width - width - margin), y: area.y + Math.max(0, area.height - height - margin), width, height };
}
