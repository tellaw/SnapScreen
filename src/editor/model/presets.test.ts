import assert from "node:assert/strict";
import { test } from "node:test";
import { PRESETS, lookFor, presetOf } from "./presets.ts";
import { baseStyle } from "./style.ts";

test("chaque mise en forme a un liseré blanc épais et se reconnaît une fois appliquée", () => {
  assert.equal(new Set(PRESETS.map((p) => p.id)).size, PRESETS.length);
  for (const p of PRESETS) {
    assert.equal(p.look.stroke, "#ffffff");
    for (const fontSize of [16, 40, 96]) {
      const look = lookFor(p, fontSize);
      assert.ok(look.strokeWidth >= fontSize * 0.2);
      assert.equal(presetOf({ ...baseStyle(), fontSize, ...look }, p.framed)?.id, p.id);
    }
  }
  assert.equal(presetOf(baseStyle(), false), undefined);
});
