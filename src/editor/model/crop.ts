// Recadrage par les poignées : la zone gardée, en pixels de l'image.

import type { Box } from "./document.ts";

export const HANDLES = ["nw", "n", "ne", "e", "se", "s", "sw", "w"] as const;
export type Handle = (typeof HANDLES)[number];

/** Plus petit côté gardé, en pixels de l'image. */
const MINIMUM = 8;

const clamp = (value: number, low: number, high: number) => Math.min(high, Math.max(low, value));

/** La zone `start` après un déplacement de la poignée de (`dx`, `dy`), sans sortir de `bounds`. */
export function dragged(start: Box, handle: Handle, dx: number, dy: number, bounds: Box): Box {
  const smallest = { x: Math.min(MINIMUM, bounds.width), y: Math.min(MINIMUM, bounds.height) };
  let left = start.x;
  let top = start.y;
  let right = start.x + start.width;
  let bottom = start.y + start.height;
  if (handle.includes("w")) left = clamp(Math.round(left + dx), bounds.x, right - smallest.x);
  if (handle.includes("e")) right = clamp(Math.round(right + dx), left + smallest.x, bounds.x + bounds.width);
  if (handle.includes("n")) top = clamp(Math.round(top + dy), bounds.y, bottom - smallest.y);
  if (handle.includes("s")) bottom = clamp(Math.round(bottom + dy), top + smallest.y, bounds.y + bounds.height);
  return { x: left, y: top, width: right - left, height: bottom - top };
}

export const sameBox = (a: Box, b: Box) => a.x === b.x && a.y === b.y && a.width === b.width && a.height === b.height;
