export interface Point {
  x: number;
  y: number;
}

export interface Rect {
  x: number;
  y: number;
  width: number;
  height: number;
}

export function rectFrom(a: Point, b: Point): Rect {
  return {
    x: Math.min(a.x, b.x),
    y: Math.min(a.y, b.y),
    width: Math.abs(a.x - b.x),
    height: Math.abs(a.y - b.y),
  };
}

const ARROWS: Record<string, [number, number]> = { ArrowLeft: [-1, 0], ArrowRight: [1, 0], ArrowUp: [0, -1], ArrowDown: [0, 1] };

/** Déplacement demandé au clavier, en pixels de l'image : 1, ou 10 avec Maj. */
export function arrowStep(key: string, shift: boolean): Point | null {
  const found = ARROWS[key];
  if (!found) return null;
  const by = shift ? 10 : 1;
  return { x: found[0] * by, y: found[1] * by };
}

/** Pixel entier le plus proche, sans sortir de l'image. */
export function clampPoint(p: Point, width: number, height: number): Point {
  return { x: Math.min(width, Math.max(0, Math.round(p.x))), y: Math.min(height, Math.max(0, Math.round(p.y))) };
}

/** Coin de la loupe : en bas à droite du pointeur, de l'autre côté faute de place. */
export function loupeAt(pointer: Point, view: { width: number; height: number }, size: { width: number; height: number }): Point {
  const gap = 24;
  const along = (at: number, taken: number, room: number) => (at + gap + taken <= room ? at + gap : at - gap - taken);
  return { x: along(pointer.x, size.width, view.width), y: along(pointer.y, size.height, view.height) };
}

/** Première fenêtre contenant le point : la liste va de la plus proche à la plus lointaine. */
export function targetAt<T extends Rect>(targets: T[], p: Point): T | null {
  return targets.find((t) => p.x >= t.x && p.y >= t.y && p.x < t.x + t.width && p.y < t.y + t.height) ?? null;
}
