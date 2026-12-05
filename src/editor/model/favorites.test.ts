import assert from "node:assert/strict";
import { test } from "node:test";
import { familyOf, parseFavorites, withFavorite } from "./favorites.ts";
import { baseStyle } from "./style.ts";

test("un style enregistré se relit, avec un nom et un identifiant libres", () => {
  const one = withFavorite([], "  ", "arrow", baseStyle());
  const two = withFavorite(one, "Alerte", "box", baseStyle());
  assert.deepEqual(two.map((f) => [f.id, f.name]), [["f1", "Style 1"], ["f2", "Alerte"]]);
  assert.deepEqual(parseFavorites(JSON.stringify(two)), two);
  assert.deepEqual(parseFavorites("abîmé"), []);
  assert.deepEqual(parseFavorites('[{"id":1}, null]'), []);
});

test("un texte et ses cadres partagent leurs styles, pas une flèche", () => {
  assert.equal(familyOf("text"), familyOf("bubble"));
  assert.notEqual(familyOf("arrow"), familyOf("rect"));
  assert.equal(familyOf("pen"), "pen");
});
