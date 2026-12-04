import assert from "node:assert/strict";
import { test } from "node:test";

import { lensFor, lensResized, link, sourceBox, sourceResized, zoomed } from "./magnifier.ts";

const image = { x: 0, y: 0, width: 1000, height: 600 };
const round = (box: object) => JSON.parse(JSON.stringify(box, (_, v) => (typeof v === "number" ? Math.round(v * 100) / 100 : v)));
const apart = (a: typeof image, b: typeof image) => a.x + a.width <= b.x || b.x + b.width <= a.x || a.y + a.height <= b.y || b.y + b.height <= a.y;

test("la loupe montre la zone entourée, à côté d'elle et dans l'image", () => {
  for (const area of [{ x: 40, y: 40, width: 120, height: 60 }, { x: 840, y: 500, width: 120, height: 60 }, { x: 440, y: 270, width: 120, height: 60 }]) {
    const lens = lensFor(area, 2, image);
    assert.deepEqual(round(sourceBox(lens)), area);
    assert.equal(lens.width, 240);
    assert.ok(apart(lens, area), "elle ne recouvre pas la zone");
    assert.ok(lens.x >= 0 && lens.y >= 0 && lens.x + lens.width <= 1000 && lens.y + lens.height <= 600);
  }
});

test("faute de place, le grossissement diminue", () => {
  const lens = lensFor({ x: 100, y: 100, width: 400, height: 300 }, 4, image);
  assert.ok(lens.magnification < 4 && lens.magnification >= 1.25);
  assert.deepEqual(round(sourceBox(lens)), { x: 100, y: 100, width: 400, height: 300 });
  assert.ok(lens.x + lens.width <= 1000 && lens.y + lens.height <= 600);
  // Zone presque aussi grande que l'image : la loupe existe quand même.
  assert.equal(lensFor(image, 2, image).magnification, 1.25);
});

test("grossir, redimensionner la loupe ou la zone", () => {
  const lens = lensFor({ x: 40, y: 40, width: 100, height: 50 }, 2, image);
  const more = zoomed(lens, 3);
  assert.deepEqual(round(sourceBox(more)), round(sourceBox(lens)));
  assert.equal(more.width, 300);
  assert.equal(more.x + more.width / 2, lens.x + lens.width / 2);
  const bigger = lensResized(lens, { x: 500, y: 200, width: 400, height: 200 });
  assert.equal(bigger.magnification, 4);
  assert.deepEqual(round(sourceBox(bigger)), round(sourceBox(lens)));
  const wider = sourceResized(lens, 200, 50);
  assert.deepEqual(round(sourceBox(wider)), { x: -10, y: 40, width: 200, height: 50 });
  assert.equal(wider.magnification, 2);
});

test("le trait va d'un bord à l'autre", () => {
  const a = { x: 0, y: 0, width: 20, height: 20 };
  const b = { x: 100, y: 0, width: 20, height: 20 };
  assert.deepEqual(link(a, b, "rect"), [20, 10, 100, 10]);
  assert.deepEqual(link(a, b, "ellipse"), [20, 10, 100, 10]);
  assert.equal(link(a, { ...a, x: 5 }, "rect"), null);
});
