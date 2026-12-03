// Documents de la première version : une couleur, trois tailles.
import { contrast, type Box, type Doc, type Item, type Point, type Style } from "./document.ts";
import { SOFT, baseStyle } from "./style.ts";

type Size = "s" | "m" | "l";
type Old = { id: string; type: string; rotation?: number; style: { color: string; size: Size; filled: boolean } } & Partial<Box> & {
    points?: number[];
    text?: string;
    tail?: Point;
    symbol?: string;
  };

const STROKE: Record<Size, number> = { s: 4, m: 8, l: 14 };
const FONT: Record<Size, number> = { s: 24, m: 36, l: 56 };
const BLOCK: Record<Size, number> = { s: 16, m: 24, l: 40 };

function upgrade(old: Old): Item {
  const { color, size, filled } = old.style;
  const base = { id: old.id, ...(old.rotation ? { rotation: old.rotation } : {}) };
  const box = { x: old.x!, y: old.y!, width: old.width!, height: old.height! };
  const at = { x: old.x!, y: old.y! };
  const style = (change: Partial<Style>): Style => ({ ...baseStyle(), stroke: color, strokeWidth: STROKE[size], fontSize: FONT[size], shadow: null, ...change });
  const soft = { ...SOFT };
  switch (old.type) {
    case "rect":
    case "ellipse":
      return { ...base, ...box, type: "shape", shape: old.type, style: style({ fill: filled ? color : null, radius: STROKE[size] / 2, shadow: soft }) };
    case "arrow":
    case "line":
      return { ...base, type: "arrow", shape: old.type, points: old.points!, control: null, style: style({ shadow: old.type === "arrow" ? soft : null }) };
    case "pen":
      return { ...base, type: "pen", points: old.points!, style: style({}) };
    case "highlighter":
      return { ...base, type: "highlighter", points: old.points!, style: style({ strokeWidth: STROKE[size] * 4 }) };
    case "blur":
      return { ...base, ...box, type: "blur", block: BLOCK[size], style: style({}) };
    case "text":
      return { ...base, ...at, type: "text", text: old.text!, style: style({ textColor: color, stroke: contrast(color), strokeWidth: FONT[size] / 8, bold: true }) };
    case "callout":
      return { ...base, ...box, type: "bubble", shape: "bubble", text: old.text!, tail: old.tail!, style: style({ fill: color, stroke: null, textColor: contrast(color), radius: 14, shadow: soft }) };
    case "step":
      return { ...base, ...at, type: "step", style: style({ fill: color, stroke: contrast(color), textColor: contrast(color), strokeWidth: 3, shadow: soft }) };
    case "stamp":
      return { ...base, ...at, type: "stamp", symbol: old.symbol!, style: style({ fontSize: FONT[size] * 2 }) };
    default:
      throw new Error("annotations illisibles");
  }
}

export function migrate(doc: { crop: Box | null; items: Old[] }): Doc {
  return { formatVersion: 2, crop: doc.crop ?? null, items: doc.items.map(upgrade) };
}
