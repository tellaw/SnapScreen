// Mises en forme toutes prêtes pour le texte : liseré blanc épais, au choix de la couleur.
import { contrast, type Style } from "./document.ts";
import { SOFT } from "./style.ts";

export interface Preset {
  id: string;
  label: string;
  /** Texte posé dans un cadre de couleur ; sinon, lettres de couleur seules. */
  framed: boolean;
  /** La police, la taille et l'italique restent ceux choisis. */
  look: Pick<Style, "fill" | "stroke" | "textColor" | "bold" | "shadow">;
}

const TINTS = [
  ["Rouge", "#e5484d"],
  ["Orange", "#f76b15"],
  ["Jaune", "#ffd60a"],
  ["Vert", "#30a46c"],
  ["Bleu", "#0090ff"],
  ["Violet", "#8e4ec6"],
  ["Rose", "#e93d82"],
  ["Noir", "#1d1d22"],
] as const;

const preset = (framed: boolean, name: string, color: string): Preset => ({
  id: `${framed ? "frame" : "text"}-${color.slice(1)}`,
  label: `${name}, ${framed ? "encadré" : "texte seul"}`,
  framed,
  look: {
    fill: framed ? color : null,
    stroke: "#ffffff",
    textColor: framed ? contrast(color) : color,
    bold: true,
    shadow: { ...SOFT },
  },
});

const within = (v: number, min: number, max: number) => Math.min(max, Math.max(min, Math.round(v)));

/** Liseré et arrondi suivent la taille du texte, comme sur l'aperçu. */
export const proportions = (framed: boolean, fontSize: number) => ({
  // Sur des lettres, la moitié du contour est cachée sous le texte.
  strokeWidth: within(fontSize * (framed ? 0.22 : 0.3), 3, 32),
  radius: within(fontSize * 0.65, 4, 80),
});

export const lookFor = (p: Preset, fontSize: number) => ({ ...p.look, ...proportions(p.framed, fontSize) });

export const PRESET_GROUPS = [true, false].map((framed) => ({
  title: framed ? "Encadré" : "Texte seul",
  presets: TINTS.map(([name, color]) => preset(framed, name, color)),
}));
export const PRESETS = PRESET_GROUPS.flatMap((g) => g.presets);

/** Mise en forme que porte exactement ce texte, encadré ou non. */
export function presetOf(style: Style, framed: boolean): Preset | undefined {
  if (style.strokeWidth !== proportions(framed, style.fontSize).strokeWidth) return undefined;
  const keys = ["fill", "stroke", "textColor"] as const;
  return PRESETS.find((p) => p.framed === framed && keys.every((k) => p.look[k] === style[k]));
}
