// Redimensionnement : unités de saisie, et annotations remises à la nouvelle taille.

import type { Box, Doc, Item, Point, Style } from "./document.ts";

export const UNITS = [
  { id: "px", label: "Pixels" },
  { id: "percent", label: "Pourcentage" },
  { id: "cm", label: "Centimètres" },
  { id: "mm", label: "Millimètres" },
  { id: "in", label: "Pouces" },
] as const;
export type Unit = (typeof UNITS)[number]["id"];

/** Plus grand côté et plus grande surface d'une image réécrite. */
export const LIMIT = 16000;
const SURFACE = 100_000_000;

export interface Size {
  width: number;
  height: number;
}

const PER_INCH = { cm: 2.54, mm: 25.4, in: 1 } as const;
export const isPhysical = (unit: Unit): unit is keyof typeof PER_INCH => unit in PER_INCH;

/** `original` : le côté actuel, en pixels ; `dpi` : points par pouce. */
export function toPixels(value: number, unit: Unit, original: number, dpi: number): number {
  if (unit === "px") return value;
  if (unit === "percent") return (value / 100) * original;
  return (value / PER_INCH[unit]) * dpi;
}

export function fromPixels(pixels: number, unit: Unit, original: number, dpi: number): number {
  const value = unit === "px" ? pixels : unit === "percent" ? (pixels / original) * 100 : (pixels / dpi) * PER_INCH[unit];
  return Math.round(value * (unit === "px" ? 1 : 100)) / 100;
}

export const fits = ({ width, height }: Size) => width >= 1 && height >= 1 && width <= LIMIT && height <= LIMIT && width * height <= SURFACE;

const round = (value: number) => Math.round(value * 100) / 100;

function scaledStyle(style: Style, by: number): Style {
  return {
    ...style,
    strokeWidth: round(style.strokeWidth * by),
    radius: round(style.radius * by),
    fontSize: Math.max(1, Math.round(style.fontSize * by)),
    shadow: style.shadow && { ...style.shadow, blur: round(style.shadow.blur * by), distance: round(style.shadow.distance * by) },
  };
}

function scaledItem(item: Item, x: number, y: number): Item {
  // Traits et textes ne se déforment pas : ils suivent la moyenne des deux côtés.
  const by = Math.sqrt(x * y);
  const point = ([px, py]: Point): Point => [px * x, py * y];
  const next = { ...item, style: scaledStyle(item.style, by) };
  if ("points" in next) {
    next.points = next.points.map((v, i) => v * (i % 2 ? y : x));
    if (next.type === "arrow" && next.control) next.control = point(next.control);
    return next;
  }
  next.x *= x;
  next.y *= y;
  if ("width" in next) {
    next.width *= x;
    next.height *= y;
  }
  if (next.type === "bubble") next.tail = point(next.tail);
  if (next.type === "magnifier") next.source = point(next.source);
  if (next.type === "blur") next.block = Math.max(2, Math.round(next.block * by));
  return next;
}

/**
 * La taille à donner à toute l'image pour que la partie montrée prenne celle
 * demandée, et le document qui l'accompagne.
 */
export function resized(doc: Doc, full: Size, wanted: Size): { size: Size; doc: Doc } {
  const shown: Box = doc.crop ?? { x: 0, y: 0, ...full };
  const x = wanted.width / shown.width;
  const y = wanted.height / shown.height;
  const size = doc.crop ? { width: Math.max(wanted.width, Math.round(full.width * x)), height: Math.max(wanted.height, Math.round(full.height * y)) } : { ...wanted };
  const crop = doc.crop && {
    x: Math.min(Math.round(doc.crop.x * x), size.width - wanted.width),
    y: Math.min(Math.round(doc.crop.y * y), size.height - wanted.height),
    ...wanted,
  };
  return { size, doc: { ...doc, crop, items: doc.items.map((item) => scaledItem(item, x, y)) } };
}
