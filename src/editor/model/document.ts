// Modèle du document : indépendant de Svelte et de Konva.
// Toutes les coordonnées sont en pixels de l'image de base.

import type { LensShape } from "./magnifier.ts";
import { migrate } from "./migrate.ts";

export type Font = "system" | "serif" | "mono" | "rounded";
export interface Shadow {
  blur: number;
  distance: number;
  /** De 0 à 1. */
  opacity: number;
}
export interface Style {
  /** `null` : pas de fond. */
  fill: string | null;
  stroke: string | null;
  textColor: string;
  strokeWidth: number;
  radius: number;
  font: Font;
  fontSize: number;
  bold: boolean;
  italic: boolean;
  shadow: Shadow | null;
}
export interface Box {
  x: number;
  y: number;
  width: number;
  height: number;
}
export type Point = [number, number];

export const SHAPES = ["rect", "rrect", "ellipse", "triangle", "diamond", "hexagon", "star", "heart"] as const;
export const BUBBLES = ["box", "square", "circle", "bubble", "bubble-round", "thought", "burst", "tag", "note"] as const;
export const ARROWS = ["arrow", "curved", "double", "block", "line", "brace"] as const;
export const BADGES = ["check", "cross", "excl", "question"] as const;
export type ShapeKind = (typeof SHAPES)[number];
export type BubbleKind = (typeof BUBBLES)[number];
export type ArrowKind = (typeof ARROWS)[number];
export type BadgeKind = (typeof BADGES)[number];

interface Base {
  id: string;
  style: Style;
  rotation?: number;
}
export type Item = Base &
  (
    | ({ type: "shape"; shape: ShapeKind } & Box)
    | ({ type: "bubble"; shape: BubbleKind; text: string; tail: Point } & Box)
    | { type: "arrow"; shape: ArrowKind; points: number[]; control: Point | null }
    | { type: "pen" | "highlighter"; points: number[] }
    | { type: "text"; x: number; y: number; text: string }
    | { type: "step"; x: number; y: number }
    | { type: "badge"; shape: BadgeKind; x: number; y: number }
    | { type: "stamp"; x: number; y: number; symbol: string }
    /** Image collée, portée par le document (`data:` URL). */
    | ({ type: "image"; src: string } & Box)
    | ({ type: "blur"; block: number } & Box)
    | ({ type: "spotlight"; dim: number } & Box)
    /** Sans `lens` : loupe ronde d'une version précédente, sans zone ni trait. */
    | ({ type: "magnifier"; magnification: number; source: Point; lens?: LensShape } & Box)
  );
export type ItemType = Item["type"];
export type Boxed = Extract<Item, Box>;

export interface Doc {
  formatVersion: 2;
  crop: Box | null;
  /** Du fond vers le dessus. */
  items: Item[];
}

export const emptyDoc = (): Doc => ({ formatVersion: 2, crop: null, items: [] });

export function parseDoc(json: string): Doc {
  const doc = JSON.parse(json) as { formatVersion: number; items: unknown };
  if (doc.formatVersion > 2) throw new Error("annotations créées par une version plus récente");
  if (![1, 2].includes(doc.formatVersion) || !Array.isArray(doc.items)) throw new Error("annotations illisibles");
  return doc.formatVersion === 1 ? migrate(doc as never) : (doc as unknown as Doc);
}

export const isBoxed = (item: Item): item is Boxed => "width" in item;
export const hasText = (item: Item): item is Extract<Item, { text: string }> => "text" in item;
/** Bulles dont la pointe vise une cible. */
export const hasTail = (kind: BubbleKind) => kind === "bubble" || kind === "bubble-round" || kind === "thought";

/** Texte lisible sur la couleur donnée. */
export function contrast(color: string): string {
  const [r, g, b] = [1, 3, 5].map((i) => parseInt(color.slice(i, i + 2), 16));
  return 0.299 * r! + 0.587 * g! + 0.114 * b! > 150 ? "#111111" : "#ffffff";
}

/** Rectangle entre deux points ; `square` contraint les proportions. */
export function boxBetween(ax: number, ay: number, bx: number, by: number, square = false): Box {
  let dx = bx - ax;
  let dy = by - ay;
  if (square) {
    const side = Math.max(Math.abs(dx), Math.abs(dy));
    dx = side * Math.sign(dx || 1);
    dy = side * Math.sign(dy || 1);
  }
  return { x: Math.min(ax, ax + dx), y: Math.min(ay, ay + dy), width: Math.abs(dx), height: Math.abs(dy) };
}

/** Pixels entiers couvrant toute la zone, bornés à l'image : un flou ne laisse pas de liseré. */
export function pixelBox(box: Box, width: number, height: number): Box | null {
  const x = Math.max(0, Math.floor(box.x));
  const y = Math.max(0, Math.floor(box.y));
  const right = Math.min(width, Math.ceil(box.x + box.width));
  const bottom = Math.min(height, Math.ceil(box.y + box.height));
  if (right <= x || bottom <= y) return null;
  return { x, y, width: right - x, height: bottom - y };
}

/**
 * Remplace sur place chaque bloc de pixels RGBA par sa moyenne. Calculé ici : la
 * réduction d'image des webviews échantillonne parfois au lieu de moyenner.
 */
export function pixelate(data: Uint8ClampedArray, width: number, height: number, block: number) {
  // Des blocs entiers, répartis sur toute la zone : aucun reste étroit et lisible au bord.
  const columns = Math.max(1, Math.floor(width / block));
  const rows = Math.max(1, Math.floor(height / block));
  for (let row = 0; row < rows; row++) {
    const top = Math.floor((row * height) / rows);
    const bottom = Math.floor(((row + 1) * height) / rows);
    for (let column = 0; column < columns; column++) {
      const left = Math.floor((column * width) / columns);
      const right = Math.floor(((column + 1) * width) / columns);
      const sum = [0, 0, 0, 0];
      for (let y = top; y < bottom; y++)
        for (let x = left; x < right; x++)
          for (let c = 0; c < 4; c++) sum[c]! += data[(y * width + x) * 4 + c]!;
      const count = (bottom - top) * (right - left);
      for (let y = top; y < bottom; y++)
        for (let x = left; x < right; x++)
          for (let c = 0; c < 4; c++) data[(y * width + x) * 4 + c] = sum[c]! / count;
    }
  }
}

/** Les étapes sont numérotées selon leur ordre : une suppression renumérote. */
export function stepNumber(items: Item[], id: string): number {
  const steps = items.filter((i) => i.type === "step").sort((a, b) => order(a.id) - order(b.id));
  return steps.findIndex((i) => i.id === id) + 1;
}

const order = (id: string) => Number(id.slice(1));

export function nextId(items: Item[]): string {
  return `o${items.reduce((max, i) => Math.max(max, order(i.id)), 0) + 1}`;
}

export function moved(item: Item, dx: number, dy: number): Item {
  if ("points" in item) {
    const points = item.points.map((v, i) => v + (i % 2 ? dy : dx));
    if (item.type === "arrow" && item.control) return { ...item, points, control: [item.control[0] + dx, item.control[1] + dy] };
    return { ...item, points };
  }
  const next = { ...item, x: item.x + dx, y: item.y + dy };
  if (next.type === "bubble") next.tail = [next.tail[0] + dx, next.tail[1] + dy];
  if (next.type === "magnifier") next.source = [next.source[0] + dx, next.source[1] + dy];
  return next;
}

/**
 * Le même document après que l'image de base a été réduite à `area` : les
 * annotations restent sur ce qu'elles désignaient.
 */
export function cropDocument(doc: Doc, area: Box): Doc {
  const items = doc.items.map((item) => moved(item, -area.x, -area.y));
  if (!doc.crop) return { ...doc, items, crop: null };
  const x = Math.max(0, doc.crop.x - area.x);
  const y = Math.max(0, doc.crop.y - area.y);
  const width = Math.min(area.width, doc.crop.x + doc.crop.width - area.x) - x;
  const height = Math.min(area.height, doc.crop.y + doc.crop.height - area.y) - y;
  const useless = width <= 0 || height <= 0 || (width === area.width && height === area.height);
  return { ...doc, items, crop: useless ? null : { x, y, width, height } };
}

/** Copie les objets au-dessus des autres, légèrement décalés. */
export function pasted(items: Item[], copies: Item[], offset: number): { items: Item[]; ids: string[] } {
  const result = [...items];
  const ids = copies.map((copy) => {
    const id = nextId(result);
    result.push({ ...moved(structuredClone(copy), offset, offset), id });
    return id;
  });
  return { items: result, ids };
}

/** Place les objets choisis tout devant ou tout au fond. */
export function reordered(items: Item[], ids: string[], to: "front" | "back"): Item[] {
  const chosen = items.filter((i) => ids.includes(i.id));
  const others = items.filter((i) => !ids.includes(i.id));
  return to === "front" ? [...others, ...chosen] : [...chosen, ...others];
}

/** Avance ou recule un objet d'un cran. */
export function shifted(items: Item[], id: string, by: 1 | -1): Item[] {
  const from = items.findIndex((i) => i.id === id);
  const to = from + by;
  if (from < 0 || to < 0 || to >= items.length) return items;
  const result = [...items];
  [result[from], result[to]] = [result[to]!, result[from]!];
  return result;
}
