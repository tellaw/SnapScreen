import assert from "node:assert/strict";
import { test } from "node:test";
import { addTags, matches, sortFolders, noFilters, type Capture, type Filters } from "./filter.ts";

const now = new Date(2026, 11, 3, 15, 0).getTime();
const capture: Capture = {
  name: "Capture-1.png",
  created_at: new Date(2026, 11, 2, 23, 0).getTime(),
  width: 10,
  height: 10,
  kind: "window",
  app: "Safari",
  title: "Facture électricité",
  description: "Relevé du compteur",
  tags: ["Maison", "urgent"],
  favorite: false,
  folder: "Maison/Énergie",
  annotated: false,
};
const found = (change: Partial<Filters>, c = capture) => matches(c, { ...noFilters(), ...change }, now);

test("recherche sans casse ni accents, tous les mots exigés", () => {
  assert.ok(found({ text: "ELECTRICITE safari" }));
  assert.ok(found({ text: "fenetre décembre" }));
  assert.ok(found({ text: "02/12" }));
  assert.ok(!found({ text: "safari chrome" }));
});

test("les périodes partent de minuit", () => {
  assert.ok(!found({ days: 1 }));
  assert.ok(found({ days: 2 }));
});

test("les filtres se cumulent", () => {
  assert.ok(found({ kind: "window", app: "Safari" }));
  assert.ok(!found({ kind: "region" }));
  assert.ok(!found({ favorites: true }));
});

test("une ancienne capture, sans informations, reste trouvable par sa date", () => {
  const old = { ...capture, kind: null, app: null, title: null, description: null, tags: [] };
  assert.ok(found({ text: "mercredi" }, old));
  assert.ok(!found({ kind: "window" }, old));
});

test("description et étiquettes sont cherchées, et on filtre par étiquette", () => {
  assert.ok(found({ text: "compteur maison" }));
  assert.ok(found({ tag: "urgent" }));
  assert.ok(!found({ tag: "urg" }));
});

test("saisie d'étiquettes", () => {
  assert.deepEqual(addTags(["Bug"], " bug, interface ,, "), ["Bug", "interface"]);
});

test("un dossier montre aussi ses sous-dossiers, pas ses homonymes", () => {
  assert.ok(found({ folder: "Maison" }));
  assert.ok(found({ folder: "Maison/Énergie" }));
  assert.ok(!found({ folder: "Mais" }));
  assert.ok(!found({ folder: "" }));
  assert.ok(found({ folder: "" }, { ...capture, folder: null }));
  assert.ok(found({ text: "energie" }));
});

test("chaque dossier précède ses sous-dossiers", () => {
  assert.deepEqual(sortFolders(["b", "a b", "a/z", "a", "a/é"]), ["a", "a/é", "a/z", "a b", "b"]);
});

test("les vues de la barre latérale", () => {
  assert.ok(found({ view: "recent" }));
  assert.ok(!found({ view: "recent" }, { ...capture, created_at: new Date(2026, 10, 20).getTime() }));
  assert.ok(!found({ view: "favorites" }));
  assert.ok(!found({ view: "annotated" }));
  assert.ok(found({ view: "annotated" }, { ...capture, annotated: true }));
});
