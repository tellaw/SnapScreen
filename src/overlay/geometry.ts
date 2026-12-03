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

/** Convertit un rectangle en pixels CSS vers les pixels de l'image capturée. */
export function toImagePixels(r: Rect, scaleX: number, scaleY: number): Rect {
  const x = Math.round(r.x * scaleX);
  const y = Math.round(r.y * scaleY);
  return {
    x,
    y,
    width: Math.round((r.x + r.width) * scaleX) - x,
    height: Math.round((r.y + r.height) * scaleY) - y,
  };
}

/** Première fenêtre contenant le point : la liste va de la plus proche à la plus lointaine. */
export function targetAt<T extends Rect>(targets: T[], p: Point): T | null {
  return targets.find((t) => p.x >= t.x && p.y >= t.y && p.x < t.x + t.width && p.y < t.y + t.height) ?? null;
}
