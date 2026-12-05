import { ARROWS, BADGES, BUBBLES, SHAPES, type Item } from "./model/document";

/** Un outil par entrée de la bibliothèque de formes, plus les outils du rail. */
export type Tool =
  | (typeof SHAPES)[number]
  | (typeof BUBBLES)[number]
  | (typeof ARROWS)[number]
  | (typeof BADGES)[number]
  | "select"
  | "text"
  | "step"
  | "stamp"
  | "pen"
  | "highlighter"
  | "spotlight"
  | "blur"
  | "magnifier"
  | "image"
  | "crop";

export const LABELS: Record<Tool, string> = {
  select: "Sélection",
  rect: "Rectangle",
  rrect: "Rectangle arrondi",
  ellipse: "Ellipse",
  triangle: "Triangle",
  diamond: "Losange",
  hexagon: "Hexagone",
  star: "Étoile",
  heart: "Cœur",
  box: "Encadré",
  square: "Carré",
  circle: "Rond",
  bubble: "Bulle de texte",
  "bubble-round": "Bulle ronde",
  thought: "Bulle de pensée",
  burst: "Éclat",
  tag: "Étiquette",
  note: "Note",
  arrow: "Flèche",
  curved: "Flèche courbe",
  double: "Double flèche",
  block: "Flèche pleine",
  line: "Ligne",
  brace: "Accolade",
  step: "Numéro",
  check: "Validé",
  cross: "Refusé",
  excl: "Attention",
  question: "Question",
  spotlight: "Spotlight",
  text: "Texte",
  stamp: "Tampons",
  pen: "Crayon",
  highlighter: "Surligneur",
  blur: "Flouter",
  magnifier: "Loupe",
  image: "Image",
  crop: "Recadrer",
};

export const KEYS: Partial<Record<Tool, string>> = {
  select: "V",
  arrow: "A",
  rect: "R",
  ellipse: "E",
  line: "L",
  bubble: "O",
  text: "T",
  step: "S",
  stamp: "M",
  pen: "P",
  highlighter: "H",
  blur: "B",
  spotlight: "G",
  magnifier: "Z",
  crop: "C",
};

export const GROUPS: { title: string; tools: Tool[] }[] = [
  { title: "Formes", tools: [...SHAPES] },
  { title: "Cadres et bulles de texte", tools: [...BUBBLES] },
  { title: "Flèches et lignes", tools: [...ARROWS] },
  { title: "Repères", tools: ["step", ...BADGES, "spotlight"] },
];
export const LIBRARY: Tool[] = GROUPS.flatMap((g) => g.tools).filter((t) => t !== "step" && t !== "spotlight");

/** Entrée de la bibliothèque correspondant à un objet. */
export const toolOf = (item: Item): Tool => ("shape" in item ? item.shape : item.type) as Tool;

export const STAMPS = ["✅", "❌", "❗", "❓", "⭐", "👍", "👎", "❤️", "🔥", "💡", "⚠️", "👀"];

const circle = (x: number, y: number, r: number) => `M${x - r} ${y}a${r} ${r} 0 1 0 ${r * 2} 0a${r} ${r} 0 1 0 ${-r * 2} 0`;
const rect = (x: number, y: number, w: number, h: number, r: number) => `M${x + r} ${y}h${w - 2 * r}a${r} ${r} 0 0 1 ${r} ${r}v${h - 2 * r}a${r} ${r} 0 0 1 ${-r} ${r}h${2 * r - w}a${r} ${r} 0 0 1 ${-r} ${-r}v${2 * r - h}a${r} ${r} 0 0 1 ${r} ${-r}z`;

/** Tracés SVG sur une grille de 24, repris de la maquette « Éditeur B+ ». */
export const ICONS: Record<string, string> = {
  select: "M5 4l13 6-5.500 1.800L10 17.500z",
  shapes: "M5 5h14a1 1 0 0 1 1 1v9a1 1 0 0 1-1 1h-7l-4 4v-4H5a1 1 0 0 1-1-1V6a1 1 0 0 1 1-1z",
  rect: rect(4, 6, 16, 12, 1.5),
  rrect: rect(3.5, 6, 17, 12, 5),
  ellipse: "M3.500 12a8.500 6 0 1 0 17 0a8.500 6 0 1 0-17 0",
  triangle: "M12 4.500l9 15.500H3z",
  diamond: "M12 3l9 9-9 9-9-9z",
  hexagon: "M8 4h8l5 8-5 8H8l-5-8z",
  star: "M12 3.500l2.600 5.400 5.900.8-4.300 4.100 1 5.900L12 17l-5.200 2.700 1-5.900-4.300-4.100 5.900-.8z",
  heart: "M12 20s-8-5-8-11a4.500 4.500 0 0 1 8-2.500A4.500 4.500 0 0 1 20 9c0 6-8 11-8 11z",
  box: rect(3, 7, 18, 10, 2),
  square: rect(4.5, 4.5, 15, 15, 2),
  circle: circle(12, 12, 8.5),
  none: "M5 7V5h14v2M12 5v14M9 19h6",
  bubble: "M5 5h14a1 1 0 0 1 1 1v9a1 1 0 0 1-1 1h-7l-4 4v-4H5a1 1 0 0 1-1-1V6a1 1 0 0 1 1-1z",
  "bubble-round": "M3.500 10a8.500 6 0 1 0 17 0a8.500 6 0 1 0-17 0M8 15.200L6 20l6-3.600",
  thought: `M7.500 15.500a4 4 0 0 1-.8-7.700 5 5 0 0 1 9.600-.6 4 4 0 0 1 .7 8.300z${circle(8.5, 19, 1.2)}${circle(5.5, 21.2, 0.8)}`,
  burst: "M12 2.500l2.300 4.400 4.800-1.400-1.300 4.900 4.100 2.800-4.500 2.200.7 5-4.600-2.200L10 21l-1-4.800-5 .2 2.400-4.300L3 8.800l5.100-.3z",
  tag: "M3 8a2 2 0 0 1 2-2h10l5 6-5 6H5a2 2 0 0 1-2-2z",
  note: "M5 4h14v11l-5 5H5zM14 20v-5h5",
  arrow: "M6 18L18 6M9 6h9v9",
  curved: "M5 19c0-8 5-12 13-12M14 3.500l4 3.500-3.500 4",
  double: "M4 12h16M8 8l-4 4 4 4M16 8l4 4-4 4",
  block: "M4 10h9V6l7 6-7 6v-4H4z",
  line: "M5 19L19 5",
  brace: "M4 9c0 2.500 1 3.500 3 3.500h2.500c1.800 0 2.500 1 2.500 2.500 0-1.500.7-2.500 2.500-2.500H17c2 0 3-1 3-3.500",
  step: `${circle(12, 12, 8.5)}M10.500 10l2.200-1.700V16`,
  check: "M5 12.500l4.500 4.500L19 7.500",
  cross: "M6 6l12 12M18 6L6 18",
  excl: `${circle(12, 12, 9)}M12 7.500v5.500M12 16.500h.01`,
  question: `${circle(12, 12, 9)}M9.600 9.600a2.500 2.500 0 1 1 3.500 2.300c-.7.4-1.100.9-1.100 1.700M12 16.700h.01`,
  spotlight: `M4 8V5a1 1 0 0 1 1-1h3M16 4h3a1 1 0 0 1 1 1v3M20 16v3a1 1 0 0 1-1 1h-3M8 20H5a1 1 0 0 1-1-1v-3${circle(12, 12, 3.5)}`,
  text: "M5 7V5h14v2M12 5v14M9 19h6",
  stamp: "M12 3.500l2.600 5.400 5.900.8-4.300 4.100 1 5.900L12 17l-5.200 2.700 1-5.900-4.300-4.100 5.900-.8z",
  pen: "M4 20l1-4L16.500 4.500a2 2 0 0 1 3 3L8 19l-4 1z",
  highlighter: "M14 5l5 5-8 8H6v-5zM4 21h16",
  blur: `${rect(4, 4, 16, 16, 2)}M9.500 4v16M14.500 4v16M4 9.500h16M4 14.500h16`,
  magnifier: `${circle(10.5, 10.5, 6)}M15 15l5 5M8.300 10.500h4.400M10.500 8.300v4.400`,
  crop: "M7 3v14h14M3 7h14v14",
  image: `${rect(4, 5, 16, 14, 2)}M4 17l5-5 4 4 3-3 4 4${circle(15.5, 9.5, 1.3)}`,
  undo: "M9 14L4 9l5-5M4 9h10a6 6 0 0 1 0 12h-3",
  redo: "M15 14l5-5-5-5M20 9H10a6 6 0 0 0 0 12h3",
  duplicate: `${rect(8, 8, 12, 12, 2)}M16 8V6a2 2 0 0 0-2-2H6a2 2 0 0 0-2 2v8a2 2 0 0 0 2 2h2`,
  trash: "M4 7h16M10 11v6M14 11v6M6 7l1 12a2 2 0 0 0 2 2h6a2 2 0 0 0 2-2l1-12M9 7V4h6v3",
  edit: "M4 20l1-4L16.500 4.500a2 2 0 0 1 3 3L8 19l-4 1z",
  export: "M12 4v11M7 11l5 5 5-5M5 20h14",
  chevron: "M7 10l5 5 5-5",
  up: "M7 14l5-5 5 5",
  minus: "M5 12h14",
  plus: "M12 5v14M5 12h14",
};
