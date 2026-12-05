// Styles par défaut. Chaque entrée de la bibliothèque retrouve son dernier style.
import type { Font, Shadow, Style } from "./document.ts";

export const SOFT: Shadow = { blur: 12, distance: 6, opacity: 0.35 };
export const SHADOWS: { label: string; shadow: Shadow }[] = [
  { label: "Douce", shadow: SOFT },
  { label: "Nette", shadow: { blur: 0, distance: 6, opacity: 0.45 } },
  { label: "Longue", shadow: { blur: 24, distance: 20, opacity: 0.3 } },
];

export const COLORS = ["#e5484d", "#f76b15", "#ffd60a", "#30a46c", "#0090ff", "#8e4ec6", "#1d1d22", "#ffffff"];

export const FONTS: { id: Font; label: string; family: string }[] = [
  { id: "system", label: "SF Pro", family: "system-ui, -apple-system, sans-serif" },
  { id: "serif", label: "Georgia", family: "Georgia, serif" },
  { id: "mono", label: "Menlo", family: "Menlo, ui-monospace, monospace" },
  { id: "rounded", label: "Arrondie", family: "ui-rounded, 'Arial Rounded MT Bold', sans-serif" },
];
export const family = (font: Font) => (FONTS.find((f) => f.id === font) ?? FONTS[0]!).family;

export const baseStyle = (): Style => ({
  fill: null,
  stroke: "#e5484d",
  textColor: "#1d1d22",
  strokeWidth: 6,
  radius: 4,
  font: "system",
  fontSize: 32,
  bold: false,
  italic: false,
  shadow: { ...SOFT },
});

/** Style initial d'une entrée de la bibliothèque (rect, bubble, arrow…). */
export function defaultStyle(tool: string): Style {
  const base = baseStyle();
  const change: Partial<Style> = ((): Partial<Style> => {
    switch (tool) {
      case "rrect":
        return { radius: 32 };
      case "star":
        return { fill: "#ffd60a", stroke: "#b78a00", strokeWidth: 4 };
      case "heart":
        return { fill: "#e5484d", stroke: null };
      case "box":
      case "square":
        return { fill: "#ffffff", strokeWidth: 4, radius: 10, bold: true };
      case "circle":
      case "bubble":
      case "bubble-round":
      case "thought":
        return { fill: "#ffffff", strokeWidth: 4, radius: 22, bold: true };
      case "burst":
        return { fill: "#ffd60a", strokeWidth: 4, bold: true };
      case "tag":
        return { fill: "#0090ff", stroke: null, textColor: "#ffffff", radius: 8, bold: true };
      case "note":
        return { fill: "#ffe680", stroke: null, radius: 4 };
      case "block":
        return { fill: "#e5484d", stroke: "#ffffff", strokeWidth: 3 };
      case "pen":
        return { shadow: null };
      case "highlighter":
        return { stroke: "#ffd60a", strokeWidth: 32, shadow: null };
      case "text":
        return { textColor: "#e5484d", stroke: "#ffffff", strokeWidth: 5, fontSize: 40, bold: true, shadow: null };
      case "step":
        return { fill: "#e5484d", stroke: "#ffffff", textColor: "#ffffff", strokeWidth: 3, bold: true };
      case "check":
        return { fill: "#30a46c", stroke: "#ffffff", textColor: "#ffffff", strokeWidth: 3 };
      case "cross":
        return { fill: "#e5484d", stroke: "#ffffff", textColor: "#ffffff", strokeWidth: 3 };
      case "excl":
        return { fill: "#f76b15", stroke: "#ffffff", textColor: "#ffffff", strokeWidth: 3, bold: true };
      case "question":
        return { fill: "#0090ff", stroke: "#ffffff", textColor: "#ffffff", strokeWidth: 3, bold: true };
      case "stamp":
        return { fontSize: 72 };
      case "spotlight":
        return { stroke: null, radius: 16, shadow: null };
      case "magnifier":
        return { stroke: "#e5484d", strokeWidth: 4 };
      case "blur":
        return { shadow: null };
      case "image":
        return { stroke: "#ffffff", strokeWidth: 0 };
      default:
        return {};
    }
  })();
  return { ...base, ...change };
}
