// Styles enregistrés par l'utilisateur, appliqués d'un clic.
import { ARROWS, BADGES, BUBBLES, SHAPES, type Style } from "./document.ts";

export interface Favorite {
  id: string;
  name: string;
  /** Genre d'objet : il redonne aussi sa forme (bulle, flèche courbe…). */
  tool: string;
  style: Style;
}

const among = (list: readonly string[], tool: string) => list.includes(tool);

/** Genres qui peuvent se prêter un style. */
export function familyOf(tool: string): string {
  if (tool === "text" || among(BUBBLES, tool)) return "text";
  if (among(ARROWS, tool)) return "arrow";
  if (among(SHAPES, tool)) return "shape";
  if (among(BADGES, tool)) return "badge";
  return tool;
}

/** Une liste absente ou abîmée ne bloque pas l'éditeur. */
export function parseFavorites(json: string | null): Favorite[] {
  try {
    const list: unknown = JSON.parse(json ?? "[]");
    return Array.isArray(list) ? list.filter((f) => typeof f?.id === "string" && typeof f.name === "string" && typeof f.tool === "string" && typeof f.style === "object" && f.style) : [];
  } catch {
    return [];
  }
}

export function withFavorite(list: Favorite[], name: string, tool: string, style: Style): Favorite[] {
  const id = `f${list.reduce((max, f) => Math.max(max, Number(f.id.slice(1)) || 0), 0) + 1}`;
  return [...list, { id, name: name.trim() || `Style ${list.length + 1}`, tool, style: structuredClone(style) }];
}
