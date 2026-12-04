// La loupe : une zone de l'image et sa copie agrandie. La zone n'est pas
// enregistrée à part : son centre est `source`, ses côtés ceux de la loupe
// divisés par le grossissement.

import type { Box, Point } from "./document.ts";

export type LensShape = "rect" | "ellipse";
export interface Lens extends Box {
  source: Point;
  magnification: number;
}

const LOWEST = 1.25;

const clamp = (value: number, low: number, high: number) => Math.min(Math.max(value, low), Math.max(low, high));
const centre = (box: Box): Point => [box.x + box.width / 2, box.y + box.height / 2];

export function sourceBox(lens: Lens): Box {
  const width = lens.width / lens.magnification;
  const height = lens.height / lens.magnification;
  return { x: lens.source[0] - width / 2, y: lens.source[1] - height / 2, width, height };
}

/**
 * La loupe d'une zone qu'on vient d'entourer : agrandie `wanted` fois, ou moins
 * faute de place, et posée à côté d'elle sans sortir de `bounds`.
 */
export function lensFor(area: Box, wanted: number, bounds: Box): Lens {
  const from = { ...area, width: Math.max(1, area.width), height: Math.max(1, area.height) };
  const [cx, cy] = centre(from);
  const gap = clamp(Math.min(bounds.width, bounds.height) * 0.04, 12, 60);
  const [right, bottom] = [bounds.x + bounds.width, bounds.y + bounds.height];
  const largest = Math.max(LOWEST, Math.min(wanted, (bounds.width * 0.8) / from.width, (bounds.height * 0.8) / from.height));
  const places = (magnification: number) => {
    const width = from.width * magnification;
    const height = from.height * magnification;
    const x = clamp(cx - width / 2, bounds.x, right - width);
    const y = clamp(cy - height / 2, bounds.y, bottom - height);
    const lens = (px: number, py: number) => ({ x: px, y: py, width, height, source: [cx, cy] as Point, magnification });
    return {
      beside: [lens(from.x + from.width + gap, y), lens(from.x - gap - width, y), lens(x, from.y + from.height + gap), lens(x, from.y - gap - height)],
      // Nulle part sans recouvrir : le coin le plus éloigné de la zone.
      corner: lens(cx < bounds.x + bounds.width / 2 ? Math.max(bounds.x, right - width) : bounds.x, cy < bounds.y + bounds.height / 2 ? Math.max(bounds.y, bottom - height) : bounds.y),
    };
  };
  const inside = (b: Box) => b.x >= bounds.x && b.y >= bounds.y && b.x + b.width <= right && b.y + b.height <= bottom;
  for (let m = largest; ; m = Math.max(LOWEST, m - 0.25)) {
    const found = places(m).beside.find(inside);
    if (found) return found;
    if (m === LOWEST) return places(largest).corner;
  }
}

/** Autre grossissement de la même zone : la loupe grandit autour de son centre. */
export function zoomed(lens: Lens, magnification: number): Lens {
  const area = sourceBox(lens);
  const [cx, cy] = centre(lens);
  const width = area.width * magnification;
  const height = area.height * magnification;
  return { ...lens, x: cx - width / 2, y: cy - height / 2, width, height, magnification };
}

/** La loupe redimensionnée à la souris montre toujours la même zone. */
export function lensResized(lens: Lens, box: Box): Lens {
  const magnification = box.width / sourceBox(lens).width;
  return { ...lens, ...box, magnification };
}

/** La zone redimensionnée garde son centre et le grossissement. */
export function sourceResized(lens: Lens, width: number, height: number): Lens {
  const [cx, cy] = centre(lens);
  const w = Math.max(8, width) * lens.magnification;
  const h = Math.max(8, height) * lens.magnification;
  return { ...lens, x: cx - w / 2, y: cy - h / 2, width: w, height: h };
}

/** Le trait qui relie la zone à la loupe, de bord à bord ; `null` si elles se touchent. */
export function link(from: Box, to: Box, shape: LensShape): [number, number, number, number] | null {
  const [ax, ay] = centre(from);
  const [bx, by] = centre(to);
  const [dx, dy] = [bx - ax, by - ay];
  if (!dx && !dy) return null;
  // Part du trajet parcourue avant de sortir de chaque forme.
  const reach = (b: Box) =>
    shape === "ellipse"
      ? 1 / Math.hypot(dx / (b.width / 2), dy / (b.height / 2))
      : Math.min(dx ? b.width / 2 / Math.abs(dx) : Infinity, dy ? b.height / 2 / Math.abs(dy) : Infinity);
  const [start, end] = [reach(from), reach(to)];
  if (start + end >= 1) return null;
  return [ax + dx * start, ay + dy * start, bx - dx * end, by - dy * end];
}
