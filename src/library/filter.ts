export type Kind = "region" | "window" | "screen" | "scroll" | "copy" | "import";
export interface Capture {
  name: string;
  /** Millisecondes depuis 1970. */
  created_at: number;
  width: number;
  height: number;
  kind: Kind | null;
  app: string | null;
  title: string | null;
  description: string | null;
  tags: string[];
  favorite: boolean;
  /** Classement « Projet/Client ». */
  folder: string | null;
  /** Porte des annotations ou un recadrage. */
  annotated: boolean;
}

export type Edits = { title: string; description: string; tags: string[]; favorite: boolean };

/** Vues d'ensemble proposées en tête de la barre latérale. */
export type View = "all" | "favorites" | "annotated" | "recent";
export const VIEWS: { id: View; label: string }[] = [
  { id: "all", label: "Toutes les captures" },
  { id: "favorites", label: "Favoris" },
  { id: "annotated", label: "Annotées" },
  { id: "recent", label: "Récentes" },
];
/** « Récentes » : les sept derniers jours. */
const RECENT = 7;

export const KINDS: Record<Kind, string> = { region: "Zone", window: "Fenêtre", screen: "Écran", scroll: "Défilement", copy: "Copie annotée", import: "Importée" };

/** `days` : 0 pour toutes les dates, 1 pour aujourd'hui, N pour les N derniers jours. */
export interface Filters {
  text: string;
  days: number;
  kind: Kind | "";
  app: string;
  tag: string;
  favorites: boolean;
  view: View;
  /** `null` : partout ; "" : les captures sans dossier ; sinon le dossier et ses sous-dossiers. */
  folder: string | null;
}

/** La capture rangée dans `own` apparaît-elle dans le dossier `folder` ? */
export const within = (own: string | null, folder: string) => (folder === "" ? !own : own === folder || !!own?.startsWith(`${folder}/`));

export const folderName = (path: string) => path.slice(path.lastIndexOf("/") + 1);
export const folderParent = (path: string) => path.slice(0, Math.max(0, path.lastIndexOf("/")));
export const joinFolder = (parent: string, name: string) => (parent ? `${parent}/${name}` : name);

/** Dossiers dans l'ordre d'une arborescence : chaque parent suivi de ses enfants. */
export function sortFolders(folders: string[]): string[] {
  const compare = new Intl.Collator("fr", { numeric: true, sensitivity: "base" }).compare;
  return [...folders].sort((a, b) => {
    const [x, y] = [a.split("/"), b.split("/")];
    for (let i = 0; i < Math.min(x.length, y.length); i++) {
      const order = compare(x[i]!, y[i]!) || (x[i]! < y[i]! ? -1 : x[i]! > y[i]! ? 1 : 0);
      if (order) return order;
    }
    return x.length - y.length;
  });
}

/** Ajoute les étiquettes saisies, séparées par des virgules, sans doublon de casse. */
export function addTags(tags: string[], input: string): string[] {
  const result = [...tags];
  for (const tag of input.split(",").map((t) => t.trim()).filter(Boolean)) {
    if (!result.some((t) => t.toLowerCase() === tag.toLowerCase())) result.push(tag);
  }
  return result;
}

export const noFilters = (): Filters => ({ text: "", days: 0, kind: "", app: "", tag: "", favorites: false, view: "all", folder: null });

/** Sans casse ni accents : « fenetre » trouve « Fenêtre ». */
const plain = (text: string) => text.normalize("NFD").replace(/\p{Diacritic}/gu, "").toLowerCase();

const longDate = new Intl.DateTimeFormat("fr", { weekday: "long", day: "numeric", month: "long", year: "numeric" });
const shortDate = new Intl.DateTimeFormat("fr", { day: "2-digit", month: "2-digit", year: "numeric" });

/** Minuit, `days - 1` jours avant aujourd'hui, en tenant compte des changements d'heure. */
function since(days: number, now: number): number {
  const date = new Date(now);
  date.setHours(0, 0, 0, 0);
  date.setDate(date.getDate() - (days - 1));
  return date.getTime();
}

/** Chaque mot cherché doit figurer dans le nom, la description, les étiquettes, l'application, le type ou la date. */
export function matches(c: Capture, f: Filters, now: number): boolean {
  if (f.folder !== null && !within(c.folder, f.folder)) return false;
  if (f.favorites && !c.favorite) return false;
  if (f.view === "favorites" && !c.favorite) return false;
  if (f.view === "annotated" && !c.annotated) return false;
  if (f.view === "recent" && c.created_at < since(RECENT, now)) return false;
  if (f.kind && c.kind !== f.kind) return false;
  if (f.app && c.app !== f.app) return false;
  if (f.tag && !c.tags.includes(f.tag)) return false;
  if (f.days && c.created_at < since(f.days, now)) return false;
  const words = plain(f.text).split(/\s+/).filter(Boolean);
  if (!words.length) return true;
  const content = plain(
    [c.title, c.description, ...c.tags, c.folder, c.app, c.kind && KINDS[c.kind], longDate.format(c.created_at), shortDate.format(c.created_at), c.name].filter(Boolean).join(" "),
  );
  return words.every((word) => content.includes(word));
}
