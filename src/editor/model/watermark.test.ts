import assert from "node:assert/strict";
import { test } from "node:test";
import { watermarkBox } from "./watermark.ts";

test("le filigrane reste en bas à droite de la zone gardée", () => {
  assert.deepEqual(watermarkBox({ x: 0, y: 0, width: 2000, height: 1000 }, 4), { x: 1736, y: 916, width: 240, height: 60 });
  const narrow = watermarkBox({ x: 50, y: 10, width: 100, height: 400 }, 4);
  assert.ok(narrow.width <= 60 && narrow.x >= 50 && narrow.x + narrow.width <= 150);
});
