import assert from "node:assert/strict";
import { test } from "node:test";

import { dragged, sameBox } from "./crop.ts";
import { cropDocument, emptyDoc, type Doc, type Item } from "./document.ts";
import { baseStyle } from "./style.ts";

const whole = { x: 0, y: 0, width: 200, height: 100 };

test("une poignée ne déplace que ses bords", () => {
  assert.deepEqual(dragged(whole, "w", 30.4, 50, whole), { x: 30, y: 0, width: 170, height: 100 });
  assert.deepEqual(dragged(whole, "se", -50, -20, whole), { x: 0, y: 0, width: 150, height: 80 });
  assert.deepEqual(dragged(whole, "n", 40, 25, whole), { x: 0, y: 25, width: 200, height: 75 });
});

test("la zone reste dans l'image montrée et garde une taille minimale", () => {
  assert.ok(sameBox(dragged(whole, "e", 500, 0, whole), whole));
  assert.deepEqual(dragged(whole, "nw", 999, 999, whole), { x: 192, y: 92, width: 8, height: 8 });
  // Après un recadrage dans l'éditeur, les poignées ne sortent pas de ce qui est montré.
  const shown = { x: 50, y: 20, width: 100, height: 60 };
  assert.deepEqual(dragged(shown, "nw", -999, -999, shown), shown);
  assert.deepEqual(dragged(shown, "e", -40, 0, shown), { x: 50, y: 20, width: 60, height: 60 });
});

test("les annotations suivent l'image recadrée", () => {
  const rect = { id: "o1", type: "shape", shape: "rect", x: 60, y: 40, width: 20, height: 10, style: baseStyle() } as Item;
  const arrow = { id: "o2", type: "arrow", shape: "arrow", points: [60, 40, 90, 70], control: [70, 50], style: baseStyle() } as Item;
  const next = cropDocument({ ...emptyDoc(), items: [rect, arrow] }, { x: 50, y: 30, width: 100, height: 60 });
  assert.deepEqual([(next.items[0] as { x: number }).x, (next.items[0] as { y: number }).y], [10, 10]);
  assert.deepEqual((next.items[1] as { points: number[] }).points, [10, 10, 40, 40]);
  assert.equal(next.crop, null);
});

test("un recadrage déjà fait dans l'éditeur est réduit à ce qui reste", () => {
  const doc: Doc = { ...emptyDoc(), crop: { x: 40, y: 20, width: 100, height: 60 } };
  assert.deepEqual(cropDocument(doc, { x: 50, y: 0, width: 150, height: 100 }).crop, { x: 0, y: 20, width: 90, height: 60 });
  // Entièrement coupé, ou couvrant toute la nouvelle image : plus rien à retenir.
  assert.equal(cropDocument(doc, { x: 150, y: 0, width: 50, height: 100 }).crop, null);
  assert.equal(cropDocument(doc, { x: 50, y: 30, width: 40, height: 20 }).crop, null);
});
