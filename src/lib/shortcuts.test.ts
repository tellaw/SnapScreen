import assert from "node:assert/strict";
import { test } from "node:test";

import { bindingFrom, shortcutText, type Pressed } from "./shortcuts.ts";

const press = (change: Partial<Pressed>): Pressed => ({ code: "", key: "", keyCode: 0, ctrlKey: false, altKey: false, shiftKey: false, metaKey: false, ...change });

test("un raccourci s'affiche avec les symboles dans l'ordre de macOS", () => {
  assert.equal(shortcutText({ keys: "Cmd+Shift+Alt+Ctrl+KeyA", key: "A" }), "⌃⌥⇧⌘A");
  assert.equal(shortcutText({ keys: "Ctrl+Shift+1", key: "1" }), "⌃⇧1");
  assert.equal(shortcutText({ keys: "", key: "" }), "");
  assert.equal(shortcutText(undefined), "");
});

test("la saisie attend une vraie touche", () => {
  assert.equal(bindingFrom(press({ code: "ShiftLeft", key: "Shift", shiftKey: true })), null);
  assert.equal(bindingFrom(press({ code: "MetaRight", key: "Meta", metaKey: true })), null);
});

test("la touche physique est enregistrée, la lettre inscrite est affichée", () => {
  // En AZERTY, la touche « A » occupe la place du « Q » américain.
  assert.deepEqual(bindingFrom(press({ code: "KeyQ", key: "a", keyCode: 65, ctrlKey: true, shiftKey: true })), { keys: "Ctrl+Shift+KeyQ", key: "A" });
  assert.deepEqual(bindingFrom(press({ code: "KeyQ", key: "æ", keyCode: 65, altKey: true, metaKey: true })), { keys: "Alt+Cmd+KeyQ", key: "A" });
});

test("chiffres, flèches et touches de fonction", () => {
  assert.deepEqual(bindingFrom(press({ code: "Digit5", key: "(", keyCode: 53, ctrlKey: true })), { keys: "Ctrl+5", key: "5" });
  assert.deepEqual(bindingFrom(press({ code: "ArrowUp", key: "ArrowUp", metaKey: true })), { keys: "Cmd+ArrowUp", key: "↑" });
  assert.deepEqual(bindingFrom(press({ code: "F6", key: "F6" })), { keys: "F6", key: "F6" });
});
