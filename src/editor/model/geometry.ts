// Tracés SVG des formes, bulles et flèches, en pixels de l'image.
import type { ArrowKind, BubbleKind, Point, ShapeKind } from "./document.ts";

const n = (v: number) => Math.round(v * 100) / 100;
const move = (p: Point) => `M${n(p[0])} ${n(p[1])}`;
const to = (p: Point) => `L${n(p[0])} ${n(p[1])}`;
const polygon = (points: Point[]) => `${move(points[0]!)}${points.slice(1).map(to).join("")}Z`;

function roundedRect(w: number, h: number, radius: number): string {
  const r = Math.max(0, Math.min(radius, w / 2, h / 2));
  if (!r) return polygon([[0, 0], [w, 0], [w, h], [0, h]]);
  const arc = (x: number, y: number) => `A${n(r)} ${n(r)} 0 0 1 ${n(x)} ${n(y)}`;
  return `M${n(r)} 0L${n(w - r)} 0${arc(w, r)}L${n(w)} ${n(h - r)}${arc(w - r, h)}L${n(r)} ${n(h)}${arc(0, h - r)}L0 ${n(r)}${arc(r, 0)}Z`;
}

function ellipse(w: number, h: number): string {
  const [a, b] = [n(w / 2), n(h / 2)];
  return `M0 ${b}A${a} ${b} 0 0 1 ${n(w)} ${b}A${a} ${b} 0 0 1 0 ${b}Z`;
}

/** Étoile dont les branches touchent les bords de la boîte. */
function star(w: number, h: number, branches: number, inner: number): string {
  const unit: Point[] = Array.from({ length: branches * 2 }, (_, i) => {
    const angle = -Math.PI / 2 + (i * Math.PI) / branches;
    const r = i % 2 ? inner : 1;
    return [Math.cos(angle) * r, Math.sin(angle) * r];
  });
  const xs = unit.map((p) => p[0]);
  const ys = unit.map((p) => p[1]);
  const [left, right, top, bottom] = [Math.min(...xs), Math.max(...xs), Math.min(...ys), Math.max(...ys)];
  return polygon(unit.map(([x, y]) => [((x - left) / (right - left)) * w, ((y - top) / (bottom - top)) * h]));
}

export function shapePath(kind: ShapeKind, w: number, h: number, radius: number): string {
  switch (kind) {
    case "rect":
    case "rrect":
      return roundedRect(w, h, radius);
    case "ellipse":
      return ellipse(w, h);
    case "triangle":
      return polygon([[w / 2, 0], [w, h], [0, h]]);
    case "diamond":
      return polygon([[w / 2, 0], [w, h / 2], [w / 2, h], [0, h / 2]]);
    case "hexagon":
      return polygon([[w / 4, 0], [(w * 3) / 4, 0], [w, h / 2], [(w * 3) / 4, h], [w / 4, h], [0, h / 2]]);
    case "star":
      return star(w, h, 5, 0.46);
    case "heart": {
      const p = (x: number, y: number) => `${n(x * w)} ${n(y * h)}`;
      return `M${p(0.5, 1)}C${p(0.2, 0.78)} ${p(0, 0.56)} ${p(0, 0.3)}C${p(0, 0.12)} ${p(0.13, 0)} ${p(0.28, 0)}C${p(0.38, 0)} ${p(0.46, 0.06)} ${p(0.5, 0.15)}C${p(0.54, 0.06)} ${p(0.62, 0)} ${p(0.72, 0)}C${p(0.87, 0)} ${p(1, 0.12)} ${p(1, 0.3)}C${p(1, 0.56)} ${p(0.8, 0.78)} ${p(0.5, 1)}Z`;
    }
  }
}

/** Rectangle arrondi dont un côté s'étire en pointe vers `tail`. */
function speech(w: number, h: number, radius: number, tail: Point): string {
  const [tx, ty] = tail;
  // Pointe à l'intérieur : pas de pointe.
  if (tx >= 0 && tx <= w && ty >= 0 && ty <= h) return roundedRect(w, h, radius);
  const r = Math.max(0, Math.min(radius, w / 3, h / 3));
  const dx = (tx - w / 2) / w;
  const dy = (ty - h / 2) / h;
  const side = Math.abs(dy) >= Math.abs(dx) ? (dy > 0 ? "bottom" : "top") : dx > 0 ? "right" : "left";
  const length = side === "top" || side === "bottom" ? w : h;
  const half = Math.min(length - 2 * r, Math.min(w, h) * 0.4) / 2;
  const along = side === "top" || side === "bottom" ? tx : ty;
  const middle = Math.min(length - r - half, Math.max(r + half, along));
  const arc = (x: number, y: number) => (r ? `A${n(r)} ${n(r)} 0 0 1 ${n(x)} ${n(y)}` : to([x, y]));
  const spike = (a: Point, b: Point) => to(a) + to(tail) + to(b);
  let d = move([r, 0]);
  if (side === "top") d += spike([middle - half, 0], [middle + half, 0]);
  d += to([w - r, 0]) + arc(w, r);
  if (side === "right") d += spike([w, middle - half], [w, middle + half]);
  d += to([w, h - r]) + arc(w - r, h);
  if (side === "bottom") d += spike([middle + half, h], [middle - half, h]);
  d += to([r, h]) + arc(0, h - r);
  if (side === "left") d += spike([0, middle + half], [0, middle - half]);
  return d + to([0, r]) + arc(r, 0) + "Z";
}

function roundSpeech(w: number, h: number, tail: Point): string {
  const [a, b] = [w / 2, h / 2];
  const [tx, ty] = tail;
  if (((tx - a) / a) ** 2 + ((ty - b) / b) ** 2 <= 1) return ellipse(w, h);
  const angle = Math.atan2((ty - b) / b, (tx - a) / a);
  const on = (t: number): Point => [a + a * Math.cos(t), b + b * Math.sin(t)];
  const start = on(angle + 0.25);
  const end = on(angle - 0.25);
  return `${move(start)}A${n(a)} ${n(b)} 0 1 1 ${n(end[0])} ${n(end[1])}${to(tail)}Z`;
}

/** Nuage : des bosses posées sur une ellipse. */
function cloud(w: number, h: number): string {
  const bumps = 11;
  const [a, b] = [w / 2, h / 2];
  const at = (i: number, scale: number): Point => {
    const t = (i / bumps) * Math.PI * 2;
    return [a + a * scale * Math.cos(t), b + b * scale * Math.sin(t)];
  };
  let d = move(at(0, 0.86));
  for (let i = 0; i < bumps; i++) {
    const control = at(i + 0.5, 1.14);
    const end = at(i + 1, 0.86);
    d += `Q${n(control[0])} ${n(control[1])} ${n(end[0])} ${n(end[1])}`;
  }
  return d + "Z";
}

/** Petites bulles menant du nuage à sa cible. */
function trail(w: number, h: number, tail: Point): string {
  const [a, b] = [w / 2, h / 2];
  const [dx, dy] = [tail[0] - a, tail[1] - b];
  const inside = Math.hypot(dx / a, dy / b);
  if (inside <= 1.1) return "";
  const from = 1 / inside;
  const small = Math.min(w, h) / 14;
  return [
    [0.3, 1],
    [0.65, 0.7],
    [1, 0.45],
  ]
    .map(([step, scale]) => {
      const t = from + (1 - from) * step!;
      const r = small * scale!;
      const [x, y] = [a + dx * t, b + dy * t];
      return `M${n(x - r)} ${n(y)}A${n(r)} ${n(r)} 0 0 1 ${n(x + r)} ${n(y)}A${n(r)} ${n(r)} 0 0 1 ${n(x - r)} ${n(y)}Z`;
    })
    .join("");
}

/** `tail` est relative au coin de la bulle. */
export function bubblePath(kind: BubbleKind, w: number, h: number, radius: number, tail: Point): string {
  switch (kind) {
    case "box":
    case "square":
      return roundedRect(w, h, radius);
    case "circle":
      return ellipse(w, h);
    case "bubble":
      return speech(w, h, radius, tail);
    case "bubble-round":
      return roundSpeech(w, h, tail);
    case "thought":
      return cloud(w, h) + trail(w, h, tail);
    case "burst":
      return star(w, h, 14, 0.78);
    case "tag": {
      const tip = Math.min(w * 0.25, h / 2);
      const r = Math.min(radius, h / 4, w / 4);
      return `M${n(r)} 0L${n(w - tip)} 0L${n(w)} ${n(h / 2)}L${n(w - tip)} ${n(h)}L${n(r)} ${n(h)}Q0 ${n(h)} 0 ${n(h - r)}L0 ${n(r)}Q0 0 ${n(r)} 0Z`;
    }
    case "note": {
      const fold = Math.min(w, h) * 0.22;
      return polygon([[0, 0], [w, 0], [w, h - fold], [w - fold, h], [0, h]]) + `${move([w - fold, h])}${to([w - fold, h - fold])}${to([w, h - fold])}`;
    }
  }
}

/** Marges du texte, en fraction de la largeur et de la hauteur du cadre. */
const INSETS: Record<BubbleKind, [number, number]> = {
  box: [0.03, 0.05],
  square: [0.06, 0.06],
  circle: [0.15, 0.15],
  bubble: [0.04, 0.06],
  "bubble-round": [0.15, 0.15],
  thought: [0.15, 0.17],
  burst: [0.19, 0.2],
  tag: [0.04, 0.05],
  note: [0.06, 0.08],
};

/** Place prise par la pointe d'une étiquette, à droite du texte. */
const tagRoom = (w: number, h: number) => Math.min(w * 0.25, h / 2) * 0.6;

/** Zone réservée au texte dans la bulle. */
export function textArea(kind: BubbleKind, w: number, h: number) {
  const [x, y] = INSETS[kind];
  const right = kind === "tag" ? tagRoom(w, h) : 0;
  return { x: w * x, y: h * y, width: w * (1 - 2 * x) - right, height: h * (1 - 2 * y) };
}

/** Cadre ajusté autour d'un texte de `width` × `height`, avec ses marges. */
export function frameSize(kind: BubbleKind, width: number, height: number, font: number) {
  const [x, y] = INSETS[kind];
  let w = width + font * 0.9;
  let h = height + font * 0.6;
  // Le rond englobe les quatre coins du texte.
  if (kind === "circle") w = h = Math.hypot(width + font * 0.4, height);
  w /= 1 - 2 * x;
  h /= 1 - 2 * y;
  if (kind === "square" || kind === "circle") w = h = Math.max(w, h);
  if (kind === "tag") w += (h / 2) * 0.6;
  return { width: w, height: h };
}

/** Point de contrôle d'une courbe nouvellement tracée. */
export function bend(points: number[]): Point {
  const [x1, y1, x2, y2] = points as [number, number, number, number];
  return [(x1 + x2) / 2 + (y2 - y1) * 0.3, (y1 + y2) / 2 - (x2 - x1) * 0.3];
}

/** Flèches qui ne sont pas une simple ligne : courbe, flèche pleine, accolade. */
export function arrowPath(kind: Extract<ArrowKind, "curved" | "block" | "brace">, points: number[], width: number, control: Point | null): string {
  const [x1, y1, x2, y2] = points as [number, number, number, number];
  const length = Math.hypot(x2 - x1, y2 - y1) || 1;
  const [ux, uy] = [(x2 - x1) / length, (y2 - y1) / length];
  /** Point repéré le long de l'axe et en travers. */
  const p = (along: number, across: number): Point => [x1 + ux * along - uy * across, y1 + uy * along + ux * across];
  if (kind === "block") {
    const shaft = Math.max(width * 2, 8);
    const head = Math.min(shaft * 3, length * 0.6);
    return polygon([p(0, -shaft), p(length - head, -shaft), p(length - head, -shaft * 2.2), p(length, 0), p(length - head, shaft * 2.2), p(length - head, shaft), p(0, shaft)]);
  }
  if (kind === "brace") {
    const depth = Math.min(40, length / 6);
    const half = length / 2;
    const q = (a: Point, b: Point) => `Q${n(a[0])} ${n(a[1])} ${n(b[0])} ${n(b[1])}`;
    return (
      move(p(0, 0)) +
      q(p(0, depth), p(depth, depth)) +
      to(p(half - depth, depth)) +
      q(p(half, depth), p(half, depth * 2)) +
      q(p(half, depth), p(half + depth, depth)) +
      to(p(length - depth, depth)) +
      q(p(length, depth), p(length, 0))
    );
  }
  const c = control ?? bend(points);
  const angle = Math.atan2(y2 - c[1], x2 - c[0]);
  const size = Math.max(14, width * 3.2);
  const wing = (turn: number): Point => [x2 - size * Math.cos(angle + turn), y2 - size * Math.sin(angle + turn)];
  return `${move([x1, y1])}Q${n(c[0])} ${n(c[1])} ${n(x2)} ${n(y2)}${move(wing(0.6))}${to([x2, y2])}${to(wing(-0.6))}`;
}
