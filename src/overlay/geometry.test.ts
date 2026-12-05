import assert from "node:assert/strict";
import { test } from "node:test";
import { arrowStep, clampPoint, loupeAt } from "./geometry.ts";

test("les flèches ajustent d'un pixel, dix avec Maj, sans sortir de l'image", () => {
  assert.deepEqual(arrowStep("ArrowLeft", false), { x: -1, y: 0 });
  assert.deepEqual(arrowStep("ArrowDown", true), { x: 0, y: 10 });
  assert.equal(arrowStep("a", false), null);
  assert.deepEqual(clampPoint({ x: -3, y: 100.4 }, 50, 90), { x: 0, y: 90 });
});

test("la loupe change de côté près des bords", () => {
  const view = { width: 800, height: 600 };
  const size = { width: 128, height: 152 };
  assert.deepEqual(loupeAt({ x: 10, y: 10 }, view, size), { x: 34, y: 34 });
  assert.deepEqual(loupeAt({ x: 790, y: 590 }, view, size), { x: 638, y: 414 });
});
