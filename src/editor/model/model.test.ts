import assert from "node:assert/strict";
import { test } from "node:test";
import { BUBBLES, SHAPES, boxBetween, emptyDoc, parseDoc, pasted, pixelBox, pixelate, reordered, shifted, stepNumber, type Item } from "./document.ts";
import { arrowPath, bubblePath, shapePath } from "./geometry.ts";
import { baseStyle } from "./style.ts";
import { createdAt, exportName } from "./filename.ts";
import { History } from "./history.ts";

const style = baseStyle();
const step = (id: string): Item => ({ id, type: "step", x: 0, y: 0, style });

test("les étapes sont renumérotées après suppression, quel que soit l'ordre d'affichage", () => {
  assert.equal(stepNumber([step("o1"), step("o2"), step("o3")], "o3"), 3);
  assert.equal(stepNumber([step("o3"), step("o1")], "o3"), 2);
});

test("le flou couvre des pixels entiers, dans l'image", () => {
  assert.deepEqual(pixelBox({ x: 1.4, y: -3, width: 2.2, height: 5.5 }, 10, 10), { x: 1, y: 0, width: 3, height: 3 });
  assert.equal(pixelBox({ x: 20, y: 0, width: 5, height: 5 }, 10, 10), null);
});

test("le flou remplace chaque bloc par sa moyenne, sans reste au bord", () => {
  // 5 × 1 pixels, blocs de 2 : deux blocs de 2 et 3 pixels, aucun pixel isolé.
  const data = new Uint8ClampedArray([0, 100, 30, 60, 240].flatMap((v) => [v, v, v, 255]));
  pixelate(data, 5, 1, 2);
  assert.deepEqual([0, 1, 2, 3, 4].map((i) => data[i * 4]), [50, 50, 110, 110, 110]);
});

test("Maj contraint les proportions, dans toutes les directions", () => {
  assert.deepEqual(boxBetween(10, 10, 4, 12, true), { x: 4, y: 10, width: 6, height: 6 });
});

test("coller crée de nouveaux identifiants et décale les copies", () => {
  const source: Item = { id: "o1", type: "arrow", shape: "curved", points: [0, 0, 5, 5], control: [1, 2], style };
  const { items, ids } = pasted([source], [source], 10);
  assert.deepEqual(ids, ["o2"]);
  assert.deepEqual("points" in items[1]! && items[1].points, [10, 10, 15, 15]);
  assert.deepEqual(items[1]!.type === "arrow" && items[1].control, [11, 12]);
  assert.deepEqual(source.points, [0, 0, 5, 5]);
});

test("ordre des objets", () => {
  const items = [step("o1"), step("o2")];
  assert.deepEqual(reordered(items, ["o1"], "front").map((i) => i.id), ["o2", "o1"]);
});

test("au moins 100 niveaux d'annulation", () => {
  const history = new History(0);
  for (let i = 1; i <= 150; i++) history.commit(i);
  for (let i = 0; i < 100; i++) history.undo();
  assert.equal(history.present, 50);
  history.redo();
  assert.equal(history.present, 51);
  history.commit(7);
  assert.equal(history.canRedo, false);
});

test("un document d'une version plus récente est refusé", () => {
  assert.deepEqual(parseDoc(JSON.stringify(emptyDoc())), emptyDoc());
  assert.throws(() => parseDoc('{"formatVersion":3,"items":[]}'), /plus récente/);
});

test("nom d'export : le titre, sinon la date", () => {
  const when = new Date(2026, 11, 3, 9, 5, 7).getTime();
  assert.equal(exportName(" Facture ", when), "Facture");
  assert.equal(exportName(null, when), "Capture 2026-12-03 09.05.07");
  assert.equal(createdAt(`Capture-${when}.png`, 0), when);
  assert.equal(createdAt("photo.png", 5), 5);
});

test("les annotations de la première version sont reprises", () => {
  const old = (type: string, more: object, filled = false) => ({ id: "o1", type, style: { color: "#e5484d", size: "m", filled }, ...more });
  const box = { x: 1, y: 2, width: 30, height: 20 };
  const doc = parseDoc(JSON.stringify({ formatVersion: 1, crop: box, items: [old("rect", box, true), old("callout", { ...box, text: "ici", tail: [0, 0] }), old("line", { points: [0, 0, 1, 1] }), old("blur", box)] }));
  assert.equal(doc.formatVersion, 2);
  assert.deepEqual(doc.crop, box);
  assert.deepEqual(doc.items.map((i) => [i.type, "shape" in i ? i.shape : null]), [["shape", "rect"], ["bubble", "bubble"], ["arrow", "line"], ["blur", null]]);
  assert.equal(doc.items[0]!.style.fill, "#e5484d");
  assert.equal(doc.items[1]!.style.textColor, "#ffffff");
  assert.equal(doc.items[2]!.style.strokeWidth, 8);
});

test("déplacer un calque d'un cran", () => {
  const items = [step("o1"), step("o2"), step("o3")];
  assert.deepEqual(shifted(items, "o1", 1).map((i) => i.id), ["o2", "o1", "o3"]);
  assert.equal(shifted(items, "o3", 1), items);
});

test("chaque forme a un tracé valide, quelle que soit la pointe", () => {
  const paths = [
    ...SHAPES.map((k) => shapePath(k, 120, 80, 12)),
    ...BUBBLES.flatMap((k) => [[-50, 200], [300, 10], [60, 40], [-90, 40]].map((t) => bubblePath(k, 120, 80, 12, t as [number, number]))),
    ...(["curved", "block", "brace"] as const).flatMap((k) => [arrowPath(k, [0, 0, 100, 50], 6, null), arrowPath(k, [5, 5, 5, 5], 6, null)]),
  ];
  for (const path of paths) {
    assert.match(path, /^M/);
    assert.doesNotMatch(path, /NaN|Infinity|undefined/);
  }
});
