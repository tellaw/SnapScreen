// Passage d'un texte seul à un texte encadré, et inversement.
import { BUBBLES, type BubbleKind, type Item, type Style } from "./model/document";
import { frameSize, textArea } from "./model/geometry";
import { lookFor, presetOf, proportions, type Preset } from "./model/presets";
import { measure } from "./shapes";

type Written = Extract<Item, { type: "text" | "bubble" }>;
export const isWritten = (item: Item): item is Written => item.type === "text" || item.type === "bubble";
export const isFrame = (kind: string): kind is BubbleKind => (BUBBLES as readonly string[]).includes(kind);

const typography = ({ font, fontSize, bold, italic }: Style) => ({ font, fontSize, bold, italic });

/** Coin haut gauche du texte lui-même. */
function origin(item: Written) {
  if (item.type === "text") return { x: item.x, y: item.y };
  const area = textArea(item.shape, item.width, item.height);
  const text = measure(item.style, item.text);
  return { x: item.x + area.x + (area.width - text.width) / 2, y: item.y + area.y + (area.height - text.height) / 2 };
}

/**
 * Entoure le texte d'un cadre ajusté, le texte restant à sa place. `look` est le
 * style habituel de ce cadre.
 */
export function framed(item: Written, kind: BubbleKind, look: Style, anchor = origin(item)): Extract<Item, { type: "bubble" }> {
  // Un cadre déjà posé garde ses couleurs.
  let style: Style =
    item.type === "bubble"
      ? item.style
      : { ...look, ...typography(item.style), textColor: look.fill === "#ffffff" && item.style.textColor !== "#ffffff" ? item.style.textColor : look.textColor };
  // La mise en forme choisie pour les prochains textes s'ajuste à leur taille.
  if (item.type === "text" && presetOf(look, true)) style = { ...style, ...proportions(true, style.fontSize) };
  const text = measure(style, item.text);
  const size = frameSize(kind, text.width, text.height, style.fontSize);
  const area = textArea(kind, size.width, size.height);
  const x = anchor.x - area.x - (area.width - text.width) / 2;
  const y = anchor.y - area.y - (area.height - text.height) / 2;
  const below: [number, number] = [x + size.width * 0.15, y + size.height * 1.6];
  const kept = item.type === "bubble" ? item.tail : below;
  const inside = kept[0] > x && kept[0] < x + size.width && kept[1] > y && kept[1] < y + size.height;
  const tail = inside ? below : kept;
  return { id: item.id, type: "bubble", shape: kind, x, y, ...size, text: item.text, tail, style };
}

/** Retire le cadre : il reste le texte, avec son style habituel `look`. */
export function unframed(item: Written, look: Style): Item {
  if (item.type === "text") return item;
  // Un texte blanc sur un fond coloré disparaîtrait : il reprend la couleur du fond.
  const color = item.style.textColor === "#ffffff" && item.style.fill ? item.style.fill : item.style.textColor;
  return { id: item.id, type: "text", ...origin(item), text: item.text, style: { ...look, ...typography(item.style), textColor: color } };
}

/**
 * Donne un autre genre et un autre style à un texte. Un cadre se resserre autour
 * du texte ; `anchor` fixe le texte en cours de saisie.
 */
export function restyled(item: Written, kind: "text" | BubbleKind, style: Style, anchor?: { x: number; y: number }): Written {
  const next = { ...item, style };
  if (kind === "text") {
    if (next.type === "text") return next;
    return { id: next.id, type: "text", ...(anchor ?? origin(next)), text: next.text, style };
  }
  // Un cadre encore vide garde les dimensions tracées.
  if (next.type === "bubble" && !anchor && !next.text.trim()) return { ...next, shape: kind };
  return { ...framed(next, kind, style, anchor), style };
}

/** Applique une mise en forme toute prête : un cadre garde sa forme, un texte seul reçoit `kind`. */
export function dressed(item: Written, preset: Preset, kind: BubbleKind, anchor?: { x: number; y: number }): Written {
  const shape = !preset.framed ? "text" : item.type === "bubble" ? item.shape : kind;
  return restyled(item, shape, { ...item.style, ...lookFor(preset, item.style.fontSize) }, anchor);
}
