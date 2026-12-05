import assert from "node:assert/strict";
import { test } from "node:test";

import { emptyDoc, type Doc, type Item } from "./document.ts";
import { fits, fromPixels, resized, toPixels } from "./resize.ts";
import { baseStyle } from "./style.ts";

test("les unités se convertissent dans les deux sens", () => {
  assert.equal(toPixels(50, "percent", 800, 144), 400);
  assert.equal(toPixels(2.54, "cm", 800, 144), 144);
  assert.equal(toPixels(25.4, "mm", 800, 72), 72);
  assert.equal(fromPixels(288, "in", 800, 144), 2);
  assert.equal(fromPixels(400, "percent", 800, 144), 50);
});

test("les annotations suivent la nouvelle taille", () => {
  const style = baseStyle();
  const items: Item[] = [
    { id: "o1", type: "shape", shape: "rect", x: 10, y: 20, width: 100, height: 40, style },
    { id: "o2", type: "arrow", shape: "arrow", points: [0, 0, 100, 100], control: [50, 20], style },
  ];
  const { size, doc } = resized({ ...emptyDoc(), items }, { width: 800, height: 400 }, { width: 400, height: 200 });
  assert.deepEqual(size, { width: 400, height: 200 });
  const [shape, arrow] = doc.items;
  assert.deepEqual(shape?.type === "shape" && [shape.x, shape.y, shape.width, shape.height], [5, 10, 50, 20]);
  assert.deepEqual(arrow?.type === "arrow" && [arrow.points, arrow.control], [[0, 0, 50, 50], [25, 10]]);
  assert.equal(shape?.style.strokeWidth, style.strokeWidth / 2);
  assert.equal(shape?.style.fontSize, style.fontSize / 2);
  assert.equal(items[0]?.style.strokeWidth, style.strokeWidth);
});

test("la taille demandée est celle de la partie montrée", () => {
  const before: Doc = { ...emptyDoc(), crop: { x: 100, y: 50, width: 400, height: 200 } };
  const { size, doc } = resized(before, { width: 800, height: 400 }, { width: 200, height: 200 });
  assert.deepEqual(size, { width: 400, height: 400 });
  assert.deepEqual(doc.crop, { x: 50, y: 50, width: 200, height: 200 });
});

test("les tailles démesurées sont refusées", () => {
  assert.ok(fits({ width: 16000, height: 100 }));
  assert.ok(!fits({ width: 16001, height: 100 }));
  assert.ok(!fits({ width: 16000, height: 16000 }));
  assert.ok(!fits({ width: 0, height: 100 }));
});
