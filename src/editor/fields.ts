// Réglages proposés par l'inspecteur pour chaque genre d'objet.
import { ARROWS, BADGES, BUBBLES, SHAPES } from "./model/document";
import type { Tool } from "./tools";

export type Field = "fill" | "stroke" | "textColor" | "font" | "strokeWidth" | "radius" | "shadow" | "size" | "block" | "dim" | "magnification" | "lens" | "symbol";

const among = (list: readonly string[], tool: Tool) => list.includes(tool);

export function fieldsOf(tool: Tool): Field[] {
  if (among(SHAPES, tool)) return ["fill", "stroke", "strokeWidth", ...(tool === "rect" || tool === "rrect" ? (["radius"] as const) : []), "shadow"];
  if (among(BUBBLES, tool)) return ["fill", "stroke", "textColor", "font", "strokeWidth", ...(["bubble", "box", "square", "tag"].includes(tool) ? (["radius"] as const) : []), "shadow"];
  if (tool === "block") return ["fill", "stroke", "strokeWidth", "shadow"];
  if (among(ARROWS, tool) || tool === "pen") return ["stroke", "strokeWidth", "shadow"];
  if (tool === "step" || among(BADGES, tool)) return ["fill", "stroke", "textColor", "strokeWidth", "size", "shadow"];
  switch (tool) {
    case "highlighter":
      return ["stroke", "strokeWidth"];
    case "text":
      return ["textColor", "stroke", "font", "strokeWidth", "shadow"];
    case "stamp":
      return ["symbol", "size", "shadow"];
    case "blur":
      return ["block"];
    case "image":
      return ["stroke", "strokeWidth", "shadow"];
    case "spotlight":
      return ["dim", "radius", "stroke", "strokeWidth"];
    case "magnifier":
      return ["lens", "magnification", "stroke", "strokeWidth", "shadow"];
    default:
      return [];
  }
}

/** Genres entre lesquels un objet peut basculer sans être redessiné. */
export function variantsOf(tool: Tool): readonly Tool[] {
  // Un texte et les cadres qui l'entourent sont interchangeables.
  if (tool === "text" || among(BUBBLES, tool)) return ["text", ...BUBBLES];
  return [SHAPES, ARROWS, BADGES].find((list) => among(list, tool)) ?? [];
}
