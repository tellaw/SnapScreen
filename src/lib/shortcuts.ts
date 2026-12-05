// Raccourcis globaux : `keys` désigne des touches physiques, lues par le cœur ;
// `key` est ce que la touche porte sur le clavier de l'utilisateur.

export type Binding = { keys: string; key: string };
export type Mode = "region" | "window" | "screen" | "scroll" | "repeat";
export type Shortcuts = Record<Mode, Binding>;

const SYMBOLS = [
  ["Ctrl", "⌃"],
  ["Alt", "⌥"],
  ["Shift", "⇧"],
  ["Cmd", "⌘"],
] as const;

/** « ⌃⇧1 » ; vide quand l'action n'a pas de raccourci. */
export function shortcutText(binding: Binding | undefined): string {
  if (!binding?.keys) return "";
  const tokens = binding.keys.split("+");
  return SYMBOLS.filter(([name]) => tokens.includes(name)).map(([, symbol]) => symbol).join("") + binding.key;
}

export type Pressed = { code: string; key: string; keyCode: number; ctrlKey: boolean; altKey: boolean; shiftKey: boolean; metaKey: boolean };

const NAMED: Record<string, string> = {
  ArrowUp: "↑",
  ArrowDown: "↓",
  ArrowLeft: "←",
  ArrowRight: "→",
  Space: "Espace",
  Enter: "↩",
  Tab: "⇥",
  PageUp: "⇞",
  PageDown: "⇟",
  Home: "↖",
  End: "↘",
};

/** La touche telle qu'elle est inscrite, quelle que soit la disposition du clavier. */
function printed(e: Pressed): string {
  const digit = /^Digit(\d)$/.exec(e.code)?.[1];
  if (digit) return digit;
  if (NAMED[e.code]) return NAMED[e.code];
  if (/^F\d{1,2}$/.test(e.code)) return e.code;
  const pad = /^Numpad(\d)$/.exec(e.code)?.[1];
  if (pad) return `pavé ${pad}`;
  // Avec ⌥, `key` porte un symbole : `keyCode` suit encore la lettre de la touche.
  if (e.keyCode >= 65 && e.keyCode <= 90) return String.fromCharCode(e.keyCode);
  if (e.key.length === 1 && e.key.trim()) return e.key.toUpperCase();
  return e.code.replace(/^Key/, "");
}

/** Le raccourci que dessine cet appui ; `null` tant que seules ⌃ ⌥ ⇧ ⌘ sont tenues. */
export function bindingFrom(e: Pressed): Binding | null {
  if (/^(Control|Alt|Shift|Meta)(Left|Right)$|^(CapsLock|Fn)$/.test(e.code) || !e.code) return null;
  const held = { Ctrl: e.ctrlKey, Alt: e.altKey, Shift: e.shiftKey, Cmd: e.metaKey };
  const tokens = SYMBOLS.map(([name]) => name).filter((name) => held[name]);
  return { keys: [...tokens, e.code.replace(/^Digit/, "")].join("+"), key: printed(e) };
}
