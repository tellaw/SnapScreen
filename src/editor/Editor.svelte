<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import Konva from "konva";
  import { onMount, tick } from "svelte";
  import CropFrame from "./CropFrame.svelte";
  import { lensFor, lensResized, sourceBox, sourceResized, zoomed } from "./model/magnifier";
  import { fieldsOf, variantsOf, type Field } from "./fields";
  import { dressed, framed, isFrame, isWritten, restyled, unframed } from "./frames";
  import Icon from "./Icon.svelte";
  import Inspector, { type Extras } from "./Inspector.svelte";
  import { ARROWS, BADGES, BUBBLES, SHAPES, boxBetween, cropDocument, emptyDoc, hasTail, hasText, isBoxed, moved, nextId, parseDoc, pasted, reordered, shifted, type ArrowKind, type BadgeKind, type Box, type BubbleKind, type Doc, type Item, type ShapeKind, type Style } from "./model/document";
  import { familyOf, parseFavorites, withFavorite, type Favorite } from "./model/favorites";
  import { createdAt, exportName } from "./model/filename";
  import { bend, textArea } from "./model/geometry";
  import { History } from "./model/history";
  import { resized, type Size } from "./model/resize";
  import { PRESETS, lookFor, presetOf, proportions, type Preset } from "./model/presets";
  import { defaultStyle, family } from "./model/style";
  import { FORMATS, copyImage, exportImage, flatten, loadImage, type Format } from "./output";
  import ResizeDialog from "./ResizeDialog.svelte";
  import ShapePanel from "./ShapePanel.svelte";
  import { dimming, loadPictures, nodeFor } from "./shapes";
  import Swatches from "./Swatches.svelte";
  import TextPanel from "./TextPanel.svelte";
  import { KEYS, LABELS, LIBRARY, STAMPS, toolOf, type Tool } from "./tools";
  import { loadWatermark, watermarkNode } from "./watermark";

  /** `libraryChanged` : une capture a été ajoutée ou réécrite d'ici. */
  let { libraryChanged }: { libraryChanged: () => void } = $props();

  /** Rail d'outils, par groupes. `shapes` ouvre la bibliothèque de formes. */
  const RAIL: (Tool | "shapes")[][] = [["select"], ["shapes"], ["text", "step", "stamp"], ["pen", "highlighter"], ["spotlight", "blur", "magnifier"], ["crop"]];

  let container: HTMLDivElement;
  let textarea = $state<HTMLTextAreaElement>();
  let stage: Konva.Stage;
  let layer: Konva.Layer;
  let overlay: Konva.Layer;
  let image: HTMLImageElement | null = null;
  let history = new History<Doc>(emptyDoc());

  let tool = $state<Tool>("arrow");
  let style = $state.raw<Style>(styleFor("arrow"));
  let extras = $state.raw<Extras>(storedExtras());
  /** Cadre des prochains textes ; `text` : aucun. */
  let frame = $state<Tool>(stored<string>("frame", "text") as Tool);
  let panel = $state(false);
  /** Lecture du texte de l'image, quand son panneau est ouvert. */
  let reading = $state.raw<{ source: Promise<Uint8Array>; zone: boolean } | null>(null);
  let menu = $state(false);
  let textMenu = $state(false);
  /** Taille de l'image montrée, tant que la boîte de redimensionnement est ouverte. */
  let sizing = $state.raw<Size | null>(null);
  /** Panneau des réglages, à droite : repliable, et son état est retenu. */
  let inspecting = $state(localStorage.getItem("inspector") !== "closed");

  function toggleInspector() {
    // La saisie en cours est validée : ses réglages disparaissent avec le panneau.
    commitText();
    inspecting = !inspecting;
    localStorage.setItem("inspector", inspecting ? "open" : "closed");
  }
  /** Choix de la zone à lire, tracée à la souris ; `box` en pixels de l'écran. */
  let zoning = $state.raw<{ from: { x: number; y: number } | null; box: Box | null } | null>(null);
  let palette = $state(false);
  let title = $state("");
  let items = $state.raw<Item[]>([]);
  let cropped = $state(false);
  let size = $state.raw({ width: 0, height: 0 });
  /** Position de la mini-barre au-dessus de la sélection. */
  let floating = $state.raw<{ x: number; y: number } | null>(null);
  /** Objet tout juste tracé, sélectionné d'office : ⌘C copie encore l'image. */
  let fresh = false;
  /** Réglage en cours de glissement, pas encore dans l'historique. */
  let pending: Item[] | null = null;
  let selected: string[] = [];
  let selection = $state.raw<Item[]>([]);
  let clipboard: Item[] = [];
  /** Image du presse-papiers système quand ces objets ont été copiés. */
  let copiedOver: Promise<string> = Promise.resolve("");
  let pasting = false;
  let favorites = $state.raw<Favorite[]>(parseFavorites(localStorage.getItem("favorites")));
  let watermark: HTMLImageElement | null = null;
  /** Fichier prêt à être glissé hors de la fenêtre. */
  let outgoing: Promise<{ png: Uint8Array; stem: string } | null> = Promise.resolve(null);
  let canUndo = $state(false);
  let canRedo = $state(false);
  let zoom = $state(1);
  let fitted = true;
  let position = { x: 0, y: 0 };
  let editing = $state.raw<{ item: Item & { text: string }; isNew: boolean; anchor?: { x: number; y: number } } | null>(null);
  let message = $state("");
  let exported = $state("");
  let notice: ReturnType<typeof setTimeout> | undefined;
  let error = $state("");
  let ready = $state(false);
  /** Place de l'image montrée à l'écran, pour le cadre de recadrage. */
  let placed = $state.raw<{ area: Box; at: { x: number; y: number }; zoom: number } | null>(null);
  /** Recadrage tracé aux poignées, en attente d'être enregistré. */
  let trim = $state.raw<Box | null>(null);
  /** Annotations illisibles : on ne les écrase pas. */
  let readOnly = $state(false);
  let saving: Promise<unknown> = Promise.resolve();
  /** Des annotations ont changé depuis l'ouverture. */
  let touched = false;
  /** La fenêtre passe à une autre capture : plus rien ne doit être écrit. */
  let gone = false;

  /** Brouillon en cours de tracé. */
  let draft: { item: Item; x: number; y: number } | null = null;
  let cropping: { x: number; y: number; box: Box } | null = null;
  let placing: (Item & { text: string }) | null = null;

  const kind = $derived(selection[0] ? toolOf(selection[0]) : editing ? toolOf(editing.item) : tool);
  const fields = $derived.by((): Field[] => {
    const kinds = editing ? [toolOf(editing.item)] : selection.length ? selection.map(toolOf) : [tool];
    return fieldsOf(kinds[0]!).filter((f) => kinds.every((k) => fieldsOf(k).includes(f)));
  });
  const preset = $derived.by(() => {
    const item = editing?.item ?? selection[0];
    if (item) return isWritten(item) ? presetOf(style, item.type === "bubble")?.id : undefined;
    // Outil Texte avec un cadre : les couleurs sont celles du cadre.
    if (tool === "text" && isFrame(frame)) return presetOf({ ...style, ...styleFor(frame) }, true)?.id;
    return presetOf(style, isFrame(tool))?.id;
  });
  const shownFavorites = $derived(kind === "select" ? favorites : favorites.filter((f) => familyOf(f.tool) === familyOf(kind)));
  const canSave = $derived(selection.length <= 1 && (["fill", "stroke", "textColor"] as const).some((f) => fields.includes(f)));
  const inLibrary = $derived(LIBRARY.includes(tool));
  const primary = $derived((["fill", "stroke", "textColor"] as const).find((f) => fields.includes(f) && (f !== "fill" || style.fill !== null)) ?? null);

  function stored<T>(key: string, fallback: T): T {
    try {
      const value = JSON.parse(localStorage.getItem(key) ?? "null");
      return value === null ? fallback : typeof fallback === "object" ? { ...fallback, ...value } : value;
    } catch {
      return fallback;
    }
  }
  function styleFor(t: Tool): Style {
    return stored(`look.${t}`, defaultStyle(t));
  }
  function storedExtras(): Extras {
    return stored("extras", { block: 24, dim: 0.55, magnification: 2, lens: "rect" as const, symbol: STAMPS[0]! });
  }

  function choose(t: Tool) {
    commitText();
    zoning = null;
    if (t === "crop") trim = null;
    const refit = tool === "crop" || t === "crop";
    tool = t;
    panel = false;
    style = styleFor(t);
    select([]);
    if (refit) fit();
  }

  /** Modifie la sélection ; `live` n'inscrit rien dans l'historique. */
  function revise(change: (item: Item) => Item, live: boolean) {
    const next = history.present.items.map((i) => (selected.includes(i.id) ? change(i) : i));
    if (!live) {
      pending = null;
      commit(next);
      return;
    }
    pending = next;
    selection = next.filter((i) => selected.includes(i.id));
    if (selection[0]) style = { ...selection[0].style };
    render();
  }

  function setStyle(change: Partial<Style>, live = false) {
    const targets: Tool[] = editing ? [toolOf(editing.item)] : selection.length ? selection.map(toolOf) : [tool];
    // Le liseré d'une mise en forme suit la taille du texte.
    const worn = PRESETS.find((p) => p.id === preset);
    const alone = editing || selection.length === 1 || (!selection.length && !(tool === "text" && isFrame(frame)));
    if (change.fontSize && worn && alone) change = { ...proportions(worn.framed, change.fontSize), ...change };
    style = { ...style, ...change };
    // Chaque outil retrouve son dernier style.
    if (!live) for (const t of targets) localStorage.setItem(`look.${t}`, JSON.stringify({ ...styleFor(t), ...change }));
    if (editing) {
      const item = { ...editing.item, style: { ...editing.item.style, ...change } };
      editing = { ...editing, item: editing.anchor && item.type === "bubble" ? framed(item, item.shape, item.style, editing.anchor) : item };
    }
    else if (selected.length) revise((i) => ({ ...i, style: { ...i.style, ...change } }), live);
    if (editing) render();
  }

  function setExtra(change: Partial<Extras>, live = false) {
    extras = { ...extras, ...change };
    if (!live) localStorage.setItem("extras", JSON.stringify(extras));
    if (!selected.length) return;
    revise((i) => {
      if (i.type === "blur" && change.block) return { ...i, block: change.block };
      if (i.type === "spotlight" && change.dim) return { ...i, dim: change.dim };
      if (i.type === "magnifier" && change.magnification) return { ...i, ...zoomed(i, change.magnification) };
      if (i.type === "magnifier" && change.lens) return { ...i, lens: change.lens };
      if (i.type === "stamp" && change.symbol) return { ...i, symbol: change.symbol };
      return i;
    }, live);
  }

  function remember(t: Tool, change: Partial<Style>) {
    localStorage.setItem(`look.${t}`, JSON.stringify({ ...styleFor(t), ...change }));
  }

  /** Habille le texte saisi ou sélectionné, sinon les prochains. */
  function applyPreset(chosen: Preset) {
    const current = editing?.item ?? selection[0];
    const written = current && isWritten(current) ? current : null;
    const shape: BubbleKind = isFrame(frame) ? frame : "box";
    const target: Tool = !chosen.framed ? "text" : written?.type === "bubble" ? written.shape : !written && isFrame(tool) ? tool : shape;
    const { fontSize } = written?.style ?? styleFor(chosen.framed && tool === "text" ? "text" : target);
    remember(target, { ...lookFor(chosen, fontSize), fontSize });
    // La graisse d'un texte encadré vient de l'outil Texte.
    if (chosen.framed) remember("text", { bold: chosen.look.bold });

    if (editing && written) {
      // Un texte neuf grandit avec la saisie, depuis le point cliqué.
      const anchor = editing.anchor ?? (editing.isNew && written.type === "text" ? { x: written.x, y: written.y } : undefined);
      const item = dressed(written, chosen, shape, anchor);
      editing = { ...editing, item, anchor };
      style = { ...item.style };
      render();
    } else if (selected.length) {
      // Sans texte, un cadre ne se retire pas : il ne resterait rien.
      revise((i) => (isWritten(i) && (chosen.framed || i.text.trim()) ? dressed(i, chosen, shape) : i), false);
    } else {
      // Les prochains textes : avec ce cadre, ou sans.
      if (tool !== "text" && !chosen.framed) choose("text");
      if (tool === "text") {
        frame = chosen.framed ? shape : "text";
        localStorage.setItem("frame", JSON.stringify(frame));
      }
      style = { ...styleFor(tool) };
    }
  }

  function keep(list: Favorite[]) {
    favorites = list;
    localStorage.setItem("favorites", JSON.stringify(list));
  }

  /** Enregistre le style de l'objet saisi ou sélectionné, sinon celui des prochains. */
  function saveFavorite(name: string) {
    const current = editing?.item ?? selection[0];
    if (current) return keep(withFavorite(favorites, name, toolOf(current), current.style));
    if (tool === "text" && isFrame(frame)) {
      const { font, fontSize, bold, italic } = style;
      return keep(withFavorite(favorites, name, frame, { ...styleFor(frame), font, fontSize, bold, italic }));
    }
    keep(withFavorite(favorites, name, tool, style));
  }

  function applyFavorite(favorite: Favorite) {
    const kind = favorite.tool as Tool;
    const family = familyOf(kind);
    const shape = isFrame(kind) ? kind : "text";
    remember(kind, favorite.style);
    if (editing) {
      const written = editing.item;
      if (!isWritten(written) || family !== "text") return;
      const anchor = editing.anchor ?? (editing.isNew && written.type === "text" ? { x: written.x, y: written.y } : undefined);
      const item = restyled(written, shape, { ...favorite.style }, anchor);
      editing = { ...editing, item, anchor };
      style = { ...item.style };
      render();
    } else if (selected.length) {
      revise((i) => {
        if (familyOf(toolOf(i)) !== family) return i;
        const look = { ...favorite.style };
        // Sans texte, un cadre ne se retire pas : il ne resterait rien.
        if (isWritten(i)) return shape === "text" && !i.text.trim() ? { ...i, style: look } : restyled(i, shape, look);
        return ("shape" in i ? { ...i, shape: kind, style: look } : { ...i, style: look }) as Item;
      }, false);
    } else if (family === "text" && !(isFrame(tool) && shape !== "text")) {
      const { font, fontSize, bold, italic, textColor } = favorite.style;
      if (shape !== "text") remember("text", { font, fontSize, bold, italic, textColor });
      if (tool !== "text") choose("text");
      frame = shape;
      localStorage.setItem("frame", JSON.stringify(frame));
      style = { ...styleFor("text") };
    } else choose(kind);
  }

  /** Change le genre de la sélection (une bulle en nuage…), sinon celui de l'outil. */
  function setVariant(variant: Tool) {
    if (editing) commitText();
    if (!selected.length) {
      if (tool !== "text") return choose(variant);
      frame = variant;
      localStorage.setItem("frame", JSON.stringify(variant));
      return;
    }
    revise((i) => {
      if (!variantsOf(toolOf(i)).includes(variant)) return i;
      if (isWritten(i)) {
        if (isFrame(variant)) return framed(i, variant, styleFor(variant));
        return i.text.trim() ? unframed(i, styleFor("text")) : i;
      }
      if (!("shape" in i)) return i;
      const next = { ...i, shape: variant } as Item;
      if (variant === "rrect") next.style = { ...i.style, radius: Math.max(32, i.style.radius) };
      else if (variant === "rect" && i.type === "shape" && i.shape === "rrect") next.style = { ...i.style, radius: 4 };
      // La flèche pleine se remplit de la couleur du trait qu'elle remplace.
      else if (variant === "block" && !i.style.fill) next.style = { ...i.style, fill: i.style.stroke ?? "#e5484d", stroke: "#ffffff", strokeWidth: 3 };
      else if (toolOf(i) === "block") next.style = { ...i.style, stroke: i.style.fill ?? i.style.stroke, strokeWidth: 6 };
      return next;
    }, false);
    if (LIBRARY.includes(tool)) tool = variant;
  }

  function select(ids: string[]) {
    selected = ids;
    selection = history.present.items.filter((i) => ids.includes(i.id));
    fresh = false;
    palette = false;
    follow();
    render();
  }

  /** L'inspecteur reflète la sélection, sinon l'outil. */
  function follow() {
    const first = selection[0];
    style = first ? { ...first.style } : styleFor(tool);
    const defaults = storedExtras();
    if (!first) extras = defaults;
    else if (first.type === "blur") extras = { ...defaults, block: first.block };
    else if (first.type === "spotlight") extras = { ...defaults, dim: first.dim };
    else if (first.type === "magnifier") extras = { ...defaults, magnification: Math.round(first.magnification * 100) / 100, lens: first.lens ?? "ellipse" };
    else if (first.type === "stamp") extras = { ...defaults, symbol: first.symbol };
  }

  function persist(doc: Doc) {
    if (readOnly || gone) return;
    touched = true;
    const json = JSON.stringify(doc);
    // En file : une écriture ancienne ne doit pas en remplacer une plus récente.
    saving = saving.then(() => invoke("save_document", { json })).catch((e) => (error = `Enregistrement impossible : ${e}`));
  }

  /** Enregistre tout. `false` s'il faut rester : recadrage en cours ou écriture refusée. */
  async function flush(): Promise<boolean> {
    // Tant que la capture se charge, il n'y a rien à écrire, et surtout pas un document vide.
    if (!ready) return !image;
    commitText();
    // Une dernière écriture : si elle échoue, l'éditeur reste sur la capture avec l'erreur.
    error = "";
    if (touched) persist(history.present);
    await saving;
    return !error;
  }

  /** À attendre avant de montrer une autre capture. */
  export async function leave(): Promise<boolean> {
    const saved = await flush();
    if (saved) gone = true;
    return saved;
  }

  /** Ferme l'éditeur une fois tout enregistré, et ramène la bibliothèque. */
  async function backToLibrary() {
    if (await flush()) invoke("show_library").catch((e) => (error = String(e)));
  }

  function changed() {
    canUndo = history.canUndo;
    canRedo = history.canRedo;
    items = history.present.items;
    cropped = history.present.crop !== null;
    persist(history.present);
    select(selected.filter((id) => history.present.items.some((i) => i.id === id)));
  }

  function commit(items: Item[], crop = history.present.crop) {
    history.commit({ formatVersion: 2, items, crop });
    changed();
  }

  function step(direction: "undo" | "redo") {
    commitText();
    trim = null;
    pending = null;
    history[direction]();
    changed();
    if (fitted) fit();
  }

  function remove() {
    if (!selected.length) return;
    commit(history.present.items.filter((i) => !selected.includes(i.id)));
  }

  function paste(copies: Item[]) {
    if (!copies.length) return;
    const result = pasted(history.present.items, copies, 24);
    selected = result.ids;
    tool = "select";
    commit(result.items);
  }

  const duplicate = () => paste(history.present.items.filter((i) => selected.includes(i.id)));

  const systemImage = () => invoke<ArrayBuffer>("clipboard_image");

  /** Empreinte (FNV-1a) pour savoir si le presse-papiers a changé d'image. */
  function fingerprint(bytes: ArrayBuffer): string {
    let hash = 0x811c9dc5;
    for (const byte of new Uint8Array(bytes)) hash = Math.imul(hash ^ byte, 0x01000193);
    return `${bytes.byteLength}:${hash >>> 0}`;
  }

  function copyObjects() {
    clipboard = structuredClone(selection);
    copiedOver = systemImage().then(fingerprint, () => "");
  }

  /** Colle ce qui a été copié en dernier : une image venue d'ailleurs, ou des objets. */
  async function pasteAny() {
    if (!ready || pasting) return;
    pasting = true;
    try {
      const bytes = await systemImage();
      if (bytes.byteLength && (!clipboard.length || fingerprint(bytes) !== (await copiedOver))) await pasteImage(bytes);
      else paste(clipboard);
      error = "";
    } catch (e) {
      error = `Collage impossible : ${e}`;
    } finally {
      pasting = false;
    }
  }

  /** Pose l'image au milieu de ce qu'on regarde, réduite si elle dépasse. */
  async function pasteImage(bytes: ArrayBuffer) {
    const src = await new Promise<string>((done, failed) => {
      const reader = new FileReader();
      reader.onload = () => done(reader.result as string);
      reader.onerror = () => failed(reader.error);
      reader.readAsDataURL(new Blob([bytes], { type: "image/png" }));
    });
    const picture = new Image();
    picture.src = src;
    await picture.decode();
    commitText();
    if (tool === "crop") choose("select");
    const area = view();
    const scale = Math.min(1, (area.width * 0.8) / picture.naturalWidth, (area.height * 0.8) / picture.naturalHeight);
    const [width, height] = [picture.naturalWidth * scale, picture.naturalHeight * scale];
    const within = (v: number, min: number, max: number) => Math.round(Math.min(max, Math.max(min, v)));
    const x = within((stage.width() / 2 - position.x) / zoom - width / 2, area.x, area.x + area.width - width);
    const y = within((stage.height() / 2 - position.y) / zoom - height / 2, area.y, area.y + area.height - height);
    const item: Item = { id: nextId(history.present.items), type: "image", src, x, y, width, height, style: { ...styleFor("image") } };
    await loadPictures([item]);
    tool = "select";
    add(item);
  }

  function uncrop() {
    trim = null;
    tool = "select";
    commit(history.present.items, null);
    fit();
  }

  function pickLayer(id: string, add: boolean) {
    commitText();
    if (tool === "crop") choose("select");
    select(add ? (selected.includes(id) ? selected.filter((s) => s !== id) : [...selected, id]) : [id]);
  }

  /** Ajoute un objet et le laisse sélectionné, prêt à être réglé. */
  function add(item: Item) {
    selected = item.type === "pen" || item.type === "highlighter" ? [] : [item.id];
    commit([...history.present.items, item]);
    fresh = true;
  }

  /**
   * Retire pour de bon les parties grisées : l'image est réécrite, l'original part
   * à la corbeille et les annotations sont replacées.
   */
  async function applyTrim() {
    commitText();
    if (!trim) return;
    const area = trim;
    await rewrite("crop_capture", { area }, cropDocument(history.present, area), "Image recadrée. L'original est dans la corbeille.");
  }

  function openResize() {
    if (tool === "crop") choose("select");
    commitText();
    menu = textMenu = panel = false;
    reading = null;
    zoning = null;
    trim = null;
    const area = view();
    sizing = { width: Math.round(area.width), height: Math.round(area.height) };
  }

  async function applyResize(wanted: Size) {
    sizing = null;
    const next = resized(history.present, { width: image!.naturalWidth, height: image!.naturalHeight }, wanted);
    await rewrite("resize_capture", { ...next.size }, next.doc, `Image redimensionnée à ${wanted.width} × ${wanted.height} px. L'original est dans la corbeille.`);
  }

  /** Réécrit l'image de la capture, avec les annotations qui vont avec. */
  async function rewrite(command: string, args: Record<string, unknown>, next: Doc, done: string) {
    if (!ready || readOnly) return;
    ready = false;
    try {
      error = "";
      // Aucune écriture ancienne ne doit arriver après la réécriture.
      await saving;
      await invoke(command, { ...args, document: JSON.stringify(next) });
      const { image: loaded, release } = await loadImage(await invoke<ArrayBuffer>("editor_image"));
      dispose();
      dispose = release;
      image = loaded;
      history = new History(next);
      trim = null;
      canUndo = canRedo = false;
      items = next.items;
      cropped = next.crop !== null;
      select([]);
      fit();
      announce(done);
      libraryChanged();
    } catch (e) {
      error = String(e);
    } finally {
      ready = true;
    }
  }

  // --- Affichage ---------------------------------------------------------

  /** Zone montrée : le recadrage, ou toute l'image pendant qu'on recadre. */
  function view(): Box {
    const full = { x: 0, y: 0, width: image!.naturalWidth, height: image!.naturalHeight };
    return tool === "crop" ? full : (history.present.crop ?? full);
  }

  function fit() {
    if (!image) return;
    const area = view();
    fitted = true;
    zoom = Math.min(1, (stage.width() - 48) / area.width, (stage.height() - 112) / area.height);
    zoom = Math.max(0.1, zoom);
    position = { x: (stage.width() - area.width * zoom) / 2 - area.x * zoom, y: (stage.height() - area.height * zoom) / 2 - area.y * zoom };
    render();
  }

  function zoomTo(next: number, around = { x: stage.width() / 2, y: stage.height() / 2 }) {
    commitText();
    next = Math.min(8, Math.max(0.1, next));
    position = { x: around.x - ((around.x - position.x) / zoom) * next, y: around.y - ((around.y - position.y) / zoom) * next };
    zoom = next;
    fitted = false;
    render();
  }

  function render() {
    if (!image) return;
    const doc = history.present;
    const committed = pending ?? doc.items;
    const shown = draft ? [...committed, draft.item] : committed;
    const area = view();
    size = { width: Math.round(area.width), height: Math.round(area.height) };
    placed = { area, at: { x: position.x + area.x * zoom, y: position.y + area.y * zoom }, zoom };
    for (const l of [layer, overlay]) {
      l.destroyChildren();
      l.position(position);
      l.scale({ x: zoom, y: zoom });
    }
    const content = new Konva.Group({ name: "content", clip: area });
    content.add(new Konva.Image({ image }));
    const dim = dimming(shown, image);
    if (dim) content.add(dim);
    // La bulle reste visible sous la zone de saisie, sans son texte.
    const visible = editing ? withEdited(editing).flatMap((i) => (i.id !== editing!.item.id ? [i] : i.type === "bubble" ? [{ ...i, text: "" }] : [])) : shown;
    for (const item of visible) {
      const node = nodeFor(item, shown, image);
      node.draggable(tool !== "crop");
      (node as Konva.Node).on("dragstart", () => (floating = null));
      (node as Konva.Node).on("dragend", () => dragged(item.id, node));
      (node as Konva.Node).on("dblclick dbltap", () => {
        if (tool !== "crop" && hasText(item)) startText(item, false);
      });
      content.add(node);
    }
    if (watermark) content.add(watermarkNode(watermark, area));
    layer.add(content);
    showHandles();
    if (tool === "crop") cropShade(area);
  }

  /** Poignées de la sélection, et de l'objet survolé s'il n'en fait pas partie. */
  function showHandles() {
    overlay.destroyChildren();
    floating = null;
    const content = layer.findOne<Konva.Group>(".content");
    if (!content || tool === "crop" || editing || draft) return;
    handles(content, selection);
    const under = history.present.items.find((i) => i.id === hovered);
    if (under && !selected.includes(under.id)) handles(content, [under]);
    place(content);
  }

  /** Pose la mini-barre au-dessus de la sélection, ou dessous faute de place. */
  function place(content: Konva.Group) {
    const boxes = selected.flatMap((id) => content.findOne(`#${id}`)?.getClientRect({ skipShadow: true }) ?? []);
    if (!boxes.length) return;
    const left = Math.min(...boxes.map((b) => b.x));
    const top = Math.min(...boxes.map((b) => b.y));
    const bottom = Math.max(...boxes.map((b) => b.y + b.height));
    const above = top - 74;
    const y = above >= 8 ? above : Math.min(stage.height() - 48, bottom + 28);
    floating = { x: Math.min(stage.width() - 190, Math.max(8, left)), y };
  }

  function hover(id: string | null) {
    container.style.cursor = id ? "move" : "";
    if (id === hovered) return;
    hovered = id;
    showHandles();
  }

  function pointed(e: Konva.KonvaEventObject<PointerEvent>) {
    // Rien ne change pendant un glissement, ni sur les poignées elles-mêmes.
    if (e.evt.buttons || draft || cropping || editing || tool === "crop") return;
    if (e.target !== stage && e.target.getLayer() === overlay) {
      container.style.cursor = "";
      return;
    }
    const id = e.target === stage ? undefined : e.target.findAncestor(".item", true)?.id();
    if (id) return hover(id);
    // Les poignées débordent de la forme : elles restent le temps de les atteindre.
    const node = hovered ? layer.findOne(`#${hovered}`) : undefined;
    const at = stage.getPointerPosition();
    if (node && at) {
      const box = node.getClientRect();
      const margin = 64;
      if (at.x > box.x - margin && at.x < box.x + box.width + margin && at.y > box.y - margin && at.y < box.y + box.height + margin) {
        container.style.cursor = "";
        return;
      }
    }
    hover(null);
  }

  let dropping = false;
  /** Objet survolé : ses poignées sont proposées quel que soit l'outil. */
  let hovered: string | null = null;

  /** Report d'un déplacement, pour tous les objets sélectionnés. */
  function dragged(id: string, node: Konva.Node) {
    // Konva signale chaque nœud déplacé ensemble : un seul report suffit.
    if (dropping) return;
    const item = history.present.items.find((i) => i.id === id);
    if (!item) return;
    const origin = "points" in item ? { x: 0, y: 0 } : item;
    const [dx, dy] = [node.x() - origin.x, node.y() - origin.y];
    const ids = selected.includes(id) ? selected : [id];
    selected = ids;
    dropping = true;
    // Seule, la loupe se détache de sa zone, qui reste sur ce qu'elle désigne.
    const alone = ids.length === 1 && item.type === "magnifier" && item.lens !== undefined;
    queueMicrotask(() => {
      dropping = false;
      commit(history.present.items.map((i) => (!ids.includes(i.id) ? i : alone && "source" in i ? { ...i, x: i.x + dx, y: i.y + dy } : moved(i, dx, dy))));
    });
  }

  function handle(x: number, y: number, apply: (x: number, y: number) => Item) {
    const dot = new Konva.Circle({ x, y, radius: 6.5 / zoom, fill: "#fff", stroke: "#3d8fe6", strokeWidth: 2 / zoom, draggable: true });
    dot.on("dragstart", () => (floating = null));
    dot.on("dragend", () => {
      const next = apply(dot.x(), dot.y());
      commit(history.present.items.map((i) => (i.id === next.id ? next : i)));
    });
    overlay.add(dot);
  }

  function handles(content: Konva.Group, group: Item[]) {
    const only = group.length === 1 ? group[0] : undefined;
    // Flèches et lignes : on déplace les extrémités, et la courbure.
    if (only?.type === "arrow") {
      for (const end of [0, 2]) {
        handle(only.points[end]!, only.points[end + 1]!, (x, y) => ({ ...only, points: only.points.map((v, i) => (i === end ? x : i === end + 1 ? y : v)) }));
      }
      if (only.shape === "curved") {
        const [cx, cy] = only.control ?? bend(only.points);
        handle(cx, cy, (x, y) => ({ ...only, control: [x, y] }));
      }
      return;
    }
    const nodes = group.map((i) => content.findOne(`#${i.id}`)).filter((n) => n !== undefined);
    if (!nodes.length) return;
    const transformer = new Konva.Transformer({
      resizeEnabled: group.every((i) => !["arrow", "step", "badge"].includes(i.type)),
      // Un flou ou une loupe restent droits : ils découpent des pixels de l'image.
      rotateEnabled: group.every((i) => ["shape", "text", "stamp", "pen", "highlighter"].includes(i.type)),
      keepRatio: group.some((i) => i.type === "text" || i.type === "stamp" || i.type === "magnifier"),
      // La loupe garde ses proportions : elle se tire par les coins.
      ...(only?.type === "magnifier" ? { enabledAnchors: ["top-left", "top-right", "bottom-left", "bottom-right"] } : {}),
      flipEnabled: false,
      ignoreStroke: true,
      borderStroke: "#3d8fe6",
      anchorStroke: "#3d8fe6",
      anchorCornerRadius: 2,
      anchorSize: 9,
    });
    overlay.add(transformer);
    // Le transformateur vit dans une autre couche de même repère que les objets.
    transformer.nodes(nodes);
    transformer.on("transformstart", () => (floating = null));
    transformer.on("transformend", () => {
      const next = history.present.items.map((item) => {
        const node = nodes.find((n) => n.id() === item.id);
        return node ? transformed(item, node) : item;
      });
      commit(next);
    });
    if (only?.type === "bubble" && hasTail(only.shape)) {
      handle(only.tail[0], only.tail[1], (x, y) => ({ ...only, tail: [x, y] }));
    }
    if (only?.type === "magnifier") {
      handle(only.source[0], only.source[1], (x, y) => ({ ...only, source: [x, y] }));
      if (only.lens) {
        // Le coin de la zone d'origine : sa taille, autour de son centre.
        const area = sourceBox(only);
        handle(area.x + area.width, area.y + area.height, (x, y) => ({ ...only, ...sourceResized(only, Math.abs(x - only.source[0]) * 2, Math.abs(y - only.source[1]) * 2) }));
      }
    }
  }

  /** Convertit la transformation d'un nœud en géométrie de l'objet. */
  function transformed(item: Item, node: Konva.Node): Item {
    const [sx, sy] = [node.scaleX(), node.scaleY()];
    const rotation = node.rotation();
    if ("points" in item) {
      const t = node.getTransform();
      const apply = (x: number, y: number): [number, number] => {
        const p = t.point({ x, y });
        return [p.x, p.y];
      };
      const points: number[] = [];
      for (let i = 0; i < item.points.length; i += 2) points.push(...apply(item.points[i]!, item.points[i + 1]!));
      if (item.type === "arrow" && item.control) return { ...item, points, control: apply(...item.control) };
      return { ...item, points };
    }
    const at = { x: node.x(), y: node.y(), rotation };
    // La pointe d'une bulle et la cible d'une loupe restent en place.
    if (item.type === "magnifier") return { ...item, ...lensResized(item, { x: at.x, y: at.y, width: item.width * sx, height: item.height * sy }) };
    if (isBoxed(item)) return { ...item, ...at, width: item.width * sx, height: item.height * sy };
    if (item.type === "text" || item.type === "stamp") {
      return { ...item, ...at, style: { ...item.style, fontSize: Math.max(8, Math.round(item.style.fontSize * sy)) } };
    }
    return { ...item, ...at };
  }

  function cropShade(area: Box) {
    const box = cropping?.box ?? history.present.crop;
    if (!box) return;
    overlay.add(
      new Konva.Shape({
        listening: false,
        sceneFunc: (c) => {
          c.beginPath();
          c.rect(area.x, area.y, area.width, area.height);
          c.rect(box.x, box.y, box.width, box.height);
          c.fillStyle = "rgba(0,0,0,0.55)";
          c.fill("evenodd");
        },
      }),
      new Konva.Rect({ ...box, stroke: "#fff", strokeWidth: 1 / zoom, dash: [6 / zoom, 4 / zoom], listening: false }),
    );
  }

  // --- Souris ------------------------------------------------------------

  const pointer = () => layer.getRelativePointerPosition()!;

  function grab(id: string, add: boolean) {
    if (add) return select(selected.includes(id) ? selected.filter((s) => s !== id) : [...selected, id]);
    fresh = false;
    if (selected.includes(id)) return;
    selected = [id];
    selection = history.present.items.filter((i) => i.id === id);
    follow();
    // Poignées seules : redessiner les objets interromprait le glissement.
    showHandles();
  }

  function down(e: Konva.KonvaEventObject<PointerEvent>) {
    if (!image || !ready || e.evt.button !== 0) return;
    panel = menu = textMenu = palette = false;
    if (editing) {
      commitText();
      return;
    }
    // Poignées : laissées à Konva.
    if (e.target !== stage && e.target.getLayer() === overlay) return;
    const { x, y } = pointer();
    if (tool !== "crop") {
      const node = e.target === stage ? undefined : e.target.findAncestor(".item", true);
      // Alt : tracer par-dessus un objet au lieu de le saisir.
      if (node && e.evt.altKey) node.draggable(false);
      else if (node) return grab(node.id(), e.evt.shiftKey);
      if (tool === "select") return select([]);
      hovered = null;
      if (selected.length) select([]);
    }
    if (tool === "crop") {
      cropping = { x, y, box: { x, y, width: 0, height: 0 } };
      return;
    }
    const base = { id: nextId(history.present.items), style: { ...styleFor(tool) } };
    if (tool === "text") {
      // La saisie s'ouvre au relâchement, sinon l'appui lui retirerait le focus.
      placing = { ...base, type: "text", x, y, text: "" };
    } else if (tool === "step") {
      add({ ...base, type: "step", x, y });
    } else if (tool === "stamp") {
      add({ ...base, type: "stamp", x, y, symbol: extras.symbol });
    } else if (among(BADGES, tool)) {
      add({ ...base, type: "badge", shape: tool as BadgeKind, x, y });
    } else {
      draft = { item: begun(base, x, y), x, y };
    }
  }

  const among = (list: readonly string[], t: Tool) => list.includes(t);

  /** Objet qui se trace en glissant. */
  function begun(base: { id: string; style: Style }, x: number, y: number): Item {
    const box = { x, y, width: 0, height: 0 };
    if (among(SHAPES, tool)) return { ...base, ...box, type: "shape", shape: tool as ShapeKind };
    if (among(BUBBLES, tool)) return { ...base, ...box, type: "bubble", shape: tool as BubbleKind, text: "", tail: [x, y] };
    if (among(ARROWS, tool)) return { ...base, type: "arrow", shape: tool as ArrowKind, points: [x, y, x, y], control: null };
    if (tool === "pen" || tool === "highlighter") return { ...base, type: tool, points: [x, y, x, y] };
    if (tool === "spotlight") return { ...base, ...box, type: "spotlight", dim: extras.dim };
    if (tool === "magnifier") return { ...base, ...box, type: "magnifier", lens: extras.lens, magnification: extras.magnification, source: [x, y] };
    return { ...base, ...box, type: "blur", block: extras.block };
  }

  function move(e: PointerEvent) {
    if (!draft && !cropping) return;
    stage.setPointersPositions(e);
    const { x, y } = pointer();
    if (cropping) {
      const area = view();
      const clamp = (v: number, max: number) => Math.round(Math.min(max, Math.max(0, v)));
      cropping.box = boxBetween(clamp(cropping.x, area.width), clamp(cropping.y, area.height), clamp(x, area.width), clamp(y, area.height), e.shiftKey);
    } else if (draft) {
      const { item } = draft;
      if (item.type === "pen") item.points.push(x, y);
      else if (item.type === "highlighter") item.points = [draft.x, draft.y, x, e.shiftKey ? draft.y : y];
      else if ("points" in item) item.points = [draft.x, draft.y, x, y];
      else if (item.type === "bubble" && hasTail(item.shape)) {
        // On tire de la cible vers la bulle.
        item.width = item.style.fontSize * 8;
        item.height = item.style.fontSize * (item.shape === "bubble" ? 3 : 4.5);
        item.x = x - item.width / 2;
        item.y = y - item.height / 2;
      } else if (item.type === "magnifier") {
        // On entoure la zone ; sa copie agrandie se pose à côté.
        Object.assign(item, lensFor(boxBetween(draft.x, draft.y, x, y, e.shiftKey), extras.magnification, view()));
      } else if (isBoxed(item)) Object.assign(item, boxBetween(draft.x, draft.y, x, y, e.shiftKey));
    }
    render();
  }

  function up() {
    if (placing) {
      startText(placing, true, isFrame(frame));
      placing = null;
    }
    if (cropping) {
      const { box } = cropping;
      cropping = null;
      if (box.width >= 8 && box.height >= 8) {
        tool = "select";
        commit(history.present.items, box);
        fit();
      } else render();
    }
    if (!draft) return;
    const { item, x, y } = draft;
    draft = null;
    const end = pointer();
    // Un simple clic ne crée pas d'objet invisible.
    if (Math.hypot(end.x - x, end.y - y) * zoom < 4) render();
    else if (item.type === "bubble") startText(item, true);
    else add(item);
  }

  // --- Texte -------------------------------------------------------------

  /** `fit` : le cadre choisi pour l'outil Texte grandit avec la saisie, depuis le point cliqué. */
  async function startText(item: Item & { text: string }, isNew: boolean, fit = false) {
    const anchor = fit && item.type === "text" ? { x: item.x, y: item.y } : undefined;
    editing = { item: anchor && isWritten(item) && isFrame(frame) ? framed(item, frame, styleFor(frame)) : { ...item }, isNew, anchor };
    selected = [];
    selection = [];
    style = { ...item.style };
    render();
    await tick();
    textarea?.focus();
  }

  const withEdited = (e: NonNullable<typeof editing>): Item[] => {
    const rest = history.present.items;
    // Un texte vide ne laisse rien, même avec le cadre de l'outil Texte.
    const empty = (e.item.type === "text" || e.anchor) && !e.item.text.trim();
    if (e.isNew) return empty ? rest : [...rest, e.item];
    return rest.flatMap((i) => (i.id === e.item.id ? (empty ? [] : [e.item]) : [i]));
  };

  function commitText() {
    if (!editing) return;
    const next = withEdited(editing);
    const { id } = editing.item;
    editing = null;
    selected = [id];
    commit(next);
    fresh = true;
  }

  function typed(text: string) {
    if (!editing) return;
    const item = { ...editing.item, text };
    editing = { ...editing, item: editing.anchor && item.type === "bubble" ? framed(item, item.shape, item.style, editing.anchor) : item };
    // Fermer la fenêtre pendant la saisie ne perd rien.
    persist({ ...history.present, items: withEdited(editing) });
  }

  function textStyle(e: NonNullable<typeof editing>) {
    const { item } = e;
    const s = item.style;
    const font = s.fontSize * zoom;
    const look = `font-size:${font}px;font-family:${family(s.font)};font-weight:${s.bold ? "bold" : "normal"};font-style:${s.italic ? "italic" : "normal"};color:${s.textColor};`;
    const rows = item.text.split("\n");
    if (item.type === "bubble") {
      const area = textArea(item.shape, item.width, item.height);
      const top = Math.max(0, (area.height * zoom - rows.length * font) / 2);
      return `${look}left:${position.x + (item.x + area.x) * zoom}px;top:${position.y + (item.y + area.y) * zoom}px;width:${area.width * zoom}px;height:${area.height * zoom}px;padding-top:${top}px;text-align:center;white-space:pre-wrap;`;
    }
    const at = item as Extract<Item, { type: "text" }>;
    return `${look}left:${position.x + at.x * zoom}px;top:${position.y + at.y * zoom}px;width:${Math.max(4, ...rows.map((r) => r.length)) + 2}ch;height:${rows.length * font + 4}px;`;
  }

  // --- Sortie ------------------------------------------------------------

  function announce(text: string, file = "") {
    message = text;
    exported = file;
    clearTimeout(notice);
    notice = setTimeout(() => (message = exported = ""), 5000);
  }

  async function output(action: (png: Uint8Array) => Promise<void>, marked = true) {
    commitText();
    try {
      await action(await flatten(image!, history.present, marked));
      error = "";
    } catch (e) {
      error = String(e);
    }
  }

  const copy = () => output(async (png) => (await copyImage(png), announce("Image copiée")));
  // La copie reste dans la bibliothèque : le filigrane viendra à sa sortie.
  const keepCopy = () => output(async (png) => (await invoke("save_copy", png), announce("Copie ajoutée à la bibliothèque"), libraryChanged()), false);
  const exportAs = (format: Format) =>
    output(async (png) => {
      const [name, title] = await Promise.all([invoke<string>("editor_capture"), invoke<string | null>("editor_title")]);
      const file = await exportImage(png, format, exportName(title, createdAt(name, Date.now())));
      announce(`Dans Téléchargements : ${file}`, file);
    });

  /** Lit le texte de ce qu'on voit, ou de la seule zone donnée, en pixels de l'image. */
  function readText(zone: Box | null = null) {
    commitText();
    textMenu = false;
    const doc = history.present;
    // Annotations comprises : ce qui est flouté ne doit pas être lu.
    reading = { source: flatten(image!, { ...doc, crop: zone ?? doc.crop }, false), zone: zone !== null };
  }

  function chooseZone() {
    if (tool === "crop") choose("select");
    commitText();
    textMenu = panel = false;
    reading = null;
    trim = null;
    select([]);
    zoning = { from: null, box: null };
  }

  const zonePoint = (e: PointerEvent & { currentTarget: HTMLElement }) => {
    const at = e.currentTarget.getBoundingClientRect();
    return { x: e.clientX - at.left, y: e.clientY - at.top };
  };

  function zoneStart(e: PointerEvent & { currentTarget: HTMLElement }) {
    if (e.button !== 0) return;
    e.preventDefault();
    e.currentTarget.setPointerCapture(e.pointerId);
    zoning = { from: zonePoint(e), box: null };
  }

  function zoneMove(e: PointerEvent & { currentTarget: HTMLElement }) {
    if (!zoning?.from) return;
    const to = zonePoint(e);
    zoning = { from: zoning.from, box: boxBetween(zoning.from.x, zoning.from.y, to.x, to.y, false) };
  }

  function zoneEnd() {
    const box = zoning?.box;
    // Un simple clic ne désigne rien : le tracé reste proposé.
    if (!box || box.width < 4 || box.height < 4) return void (zoning &&= { from: null, box: null });
    zoning = null;
    const area = view();
    const within = (v: number, min: number, max: number) => Math.round(Math.min(max, Math.max(min, v)));
    const left = within((box.x - position.x) / zoom, area.x, area.x + area.width);
    const top = within((box.y - position.y) / zoom, area.y, area.y + area.height);
    const width = within((box.x + box.width - position.x) / zoom, area.x, area.x + area.width) - left;
    const height = within((box.y + box.height - position.y) / zoom, area.y, area.y + area.height) - top;
    // Tracée à côté de l'image : rien à lire.
    if (width < 4 || height < 4) return;
    readText({ x: left, y: top, width, height });
  }

  // --- Menu --------------------------------------------------------------

  /** Exécute une entrée du menu en haut de l'écran. */
  export function command(action: string) {
    if (action === "panel") return toggleInspector();
    if (!ready || sizing) return;
    if (action.startsWith("tool-")) return choose(action.slice(5) as Tool);
    if (action.startsWith("export-")) return void exportAs(action.slice(7) as Format);
    const run: Record<string, () => unknown> = {
      copy,
      "keep-copy": keepCopy,
      undo: () => step("undo"),
      redo: () => step("redo"),
      resize: () => !readOnly && openResize(),
      "text-zone": chooseZone,
      "text-all": () => readText(),
      shapes: () => (panel = !panel),
      duplicate,
      delete: remove,
      front: () => selected.length && commit(reordered(history.present.items, selected, "front")),
      back: () => selected.length && commit(reordered(history.present.items, selected, "back")),
      fit,
      actual: () => zoomTo(1),
      "zoom-in": () => zoomTo(zoom * 1.25),
      "zoom-out": () => zoomTo(zoom / 1.25),
    };
    run[action]?.();
  }

  // --- Clavier -----------------------------------------------------------

  function key(e: KeyboardEvent) {
    if (!ready || editing || sizing) return;
    if ((e.target as HTMLElement).matches?.("input, select, textarea")) return;
    const command = e.metaKey || e.ctrlKey;
    const k = e.key.toLowerCase();
    // Un recadrage en attente prend la main sur l'enregistrement et l'annulation.
    if (zoning && k === "escape") {
      zoning = null;
      e.preventDefault();
      return;
    }
    if (trim && ((command && (k === "s" || k === "z")) || k === "escape")) {
      if (k === "s") void applyTrim();
      else trim = null;
      e.preventDefault();
      return;
    }
    if (command) {
      if (k === "z") step(e.shiftKey ? "redo" : "undo");
      else if (k === "y") step("redo");
      else if (k === "c") {
        if (selection.length && !fresh) copyObjects();
        else copy();
      } else if (k === "x") {
        copyObjects();
        remove();
      } else if (k === "v") void pasteAny();
      else if (k === "d") duplicate();
      else if (k === "s") exportAs("png");
      else if (k === "a") {
        tool = "select";
        select(history.present.items.map((i) => i.id));
      } else if (e.code === "Digit0") fit();
      else if (e.code === "Digit1") zoomTo(1);
      else return;
      e.preventDefault();
      return;
    }
    const found = (Object.keys(KEYS) as Tool[]).find((t) => KEYS[t]!.toLowerCase() === k);
    if (found) choose(found);
    else if (k === "f") panel = !panel;
    else if (k === "delete" || k === "backspace") remove();
    else if (k === "escape") {
      if (panel || menu || textMenu || palette) panel = menu = textMenu = palette = false;
      else select([]);
    }
    else if ((k === "[" || k === "]") && selected.length) commit(reordered(history.present.items, selected, k === "]" ? "front" : "back"));
    else if (k.startsWith("arrow") && selected.length) {
      const d = e.shiftKey ? 10 : 1;
      const dx = k === "arrowleft" ? -d : k === "arrowright" ? d : 0;
      const dy = k === "arrowup" ? -d : k === "arrowdown" ? d : 0;
      commit(history.present.items.map((i) => (selected.includes(i.id) ? moved(i, dx, dy) : i)));
    } else return;
    e.preventDefault();
  }

  /** « Coller » du menu : le clavier, lui, passe par `key`. */
  function pasteFromMenu(e: ClipboardEvent) {
    if (editing || sizing || (e.target as HTMLElement).matches?.("input, textarea")) return;
    e.preventDefault();
    void pasteAny();
  }

  /** Prépare le fichier dès l'appui : le glissement doit partir sans attendre. */
  function prepareDrag() {
    if (!ready) return;
    commitText();
    outgoing = (async () => {
      const png = await flatten(image!, history.present);
      const [name, title] = await Promise.all([invoke<string>("editor_capture"), invoke<string | null>("editor_title")]);
      return { png, stem: exportName(title, createdAt(name, Date.now())) };
    })().catch((e) => ((error = String(e)), null));
  }

  async function dragOut(e: DragEvent) {
    e.preventDefault();
    const file = await outgoing;
    if (!file) return;
    invoke("drag_image", file.png, { headers: { stem: encodeURIComponent(file.stem) } }).catch((e) => (error = `Glisser-déposer impossible : ${e}`));
  }

  function wheel(e: WheelEvent) {
    e.preventDefault();
    if (!image) return;
    // Le pincement du pavé tactile arrive avec Ctrl.
    if (e.ctrlKey || e.metaKey) {
      zoomTo(zoom * Math.exp(-e.deltaY / 200), { x: e.offsetX, y: e.offsetY });
    } else {
      commitText();
      position = { x: position.x - e.deltaX, y: position.y - e.deltaY };
      fitted = false;
      render();
    }
  }

  /** Libère l'image chargée. */
  let dispose = () => {};

  onMount(() => {
    stage = new Konva.Stage({ container, width: container.clientWidth, height: container.clientHeight });
    layer = new Konva.Layer();
    overlay = new Konva.Layer();
    stage.add(layer, overlay);
    stage.on("pointerdown", down);
    stage.on("pointermove", pointed);
    container.addEventListener("wheel", wheel, { passive: false });
    const resize = new ResizeObserver(() => {
      stage.size({ width: container.clientWidth, height: container.clientHeight });
      if (fitted) fit();
      else render();
    });
    resize.observe(container);

    (async () => {
      try {
        const bytes = await invoke<ArrayBuffer>("editor_image");
        const { image: loaded, release } = await loadImage(bytes);
        if (gone) return release();
        dispose = release;
        try {
          const json = await invoke<string | null>("load_document");
          if (json) history = new History(parseDoc(json));
        } catch (e) {
          readOnly = true;
          error = `${e} — les modifications ne seront pas enregistrées.`;
        }
        // Ni une image collée abîmée ni le filigrane n'empêchent d'ouvrir la capture.
        await loadPictures(history.present.items).catch((e) => (error = `Image collée illisible : ${e}`));
        watermark = await loadWatermark().catch(() => null);
        if (gone) return;
        image = loaded;
        items = history.present.items;
        cropped = history.present.crop !== null;
        ready = true;
        invoke<string | null>("editor_title").then((t) => (title = t ?? "")).catch(() => {});
        fit();
      } catch (e) {
        error = String(e);
      }
    })();

    return () => {
      gone = true;
      clearTimeout(notice);
      resize.disconnect();
      stage.destroy();
      dispose();
    };
  });
</script>

<svelte:window onkeydown={key} onpointermove={move} onpointerup={up} onpaste={pasteFromMenu} />

{#if sizing}
  <ResizeDialog current={sizing} apply={applyResize} close={() => (sizing = null)} />
{/if}

<div class="editor">
  <header>
    <svg class="logo" width="26" height="26" viewBox="0 0 32 32" role="img" aria-label="SnapScreen">
      <defs><linearGradient id="logo" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#3b97ff" /><stop offset="1" stop-color="#0a56c8" /></linearGradient></defs>
      <rect width="32" height="32" rx="9" fill="url(#logo)" />
      <path d="M9 13V11a2 2 0 0 1 2-2h2M19 9h2a2 2 0 0 1 2 2v2M23 19v2a2 2 0 0 1-2 2h-2M13 23h-2a2 2 0 0 1-2-2v-2" fill="none" stroke="#fff" stroke-width="2" stroke-linecap="round" />
      <circle cx="16" cy="16" r="2.6" fill="#fff" />
    </svg>
    <button class="text back" title="Fermer et revenir à la bibliothèque" onclick={backToLibrary}>
      <svg width="16" height="16" viewBox="0 0 24 24" aria-hidden="true"><path d="M15 6l-6 6 6 6" /></svg>Bibliothèque
    </button>
    <span class="title">{title || "Capture"}</span>
    <span class="status" role="status">{message}</span>
    {#if exported}
      <button class="link" onclick={() => invoke("reveal_export", { name: exported }).catch((e) => (error = String(e)))}>Afficher</button>
    {/if}
    <button class="square" aria-label="Annuler" title="Annuler (⌘Z)" disabled={!canUndo} onclick={() => step("undo")}><Icon name="undo" size={19} /></button>
    <button class="square" aria-label="Rétablir" title="Rétablir (⇧⌘Z)" disabled={!canRedo} onclick={() => step("redo")}><Icon name="redo" size={19} /></button>
    <button class="text" title="Ajouter une copie annotée à la bibliothèque" disabled={!ready} onclick={keepCopy}>Dupliquer</button>
    <button class="text" title="Changer la taille de l'image" disabled={!ready || readOnly} onclick={openResize}>Redimensionner</button>
    <div class="menu">
      <button class="text" title="Extraire le texte (OCR)" aria-haspopup="menu" aria-expanded={textMenu} disabled={!ready} onclick={() => { menu = false; textMenu = !textMenu; }}>
        Texte<Icon name="chevron" size={14} />
      </button>
      {#if textMenu}
        <div class="items" role="menu">
          <button role="menuitem" onclick={chooseZone}><span>Sélectionner une zone</span></button>
          <button role="menuitem" onclick={() => readText()}><span>Toute l'image</span></button>
          <p>Lecture du texte, hors ligne</p>
        </div>
      {/if}
    </div>
    <!-- Un bloc, pas un bouton : WebKit ne fait pas glisser les boutons. -->
    <div class="drag" class:off={!ready} role="button" tabindex="-1" draggable={ready} title="Glisser l'image vers le Finder, un mail ou une messagerie" onpointerdown={prepareDrag} ondragstart={dragOut}>⠿ Glisser</div>
    <div class="menu">
      <button class="secondary" aria-haspopup="menu" aria-expanded={menu} disabled={!ready} onclick={() => { textMenu = false; menu = !menu; }}>
        <Icon name="export" size={16} />Exporter<Icon name="chevron" size={14} />
      </button>
      {#if menu}
        <div class="items" role="menu">
          {#each FORMATS as format (format.id)}
            <button role="menuitem" onclick={() => { menu = false; exportAs(format.id); }}>
              <span>{format.label}</span><span class="hint">{format.id === "png" ? "⌘S" : ""}</span>
            </button>
          {/each}
          <p>Enregistré dans Téléchargements</p>
        </div>
      {/if}
    </div>
    <button class="primary" title="Copier l'image (⌘C)" disabled={!ready} onclick={copy}><Icon name="duplicate" size={16} />Copier</button>
    <button class="square side" class:on={inspecting} aria-label="Afficher ou masquer le panneau de droite" title="{inspecting ? "Masquer" : "Afficher"} le panneau de droite" aria-pressed={inspecting} onclick={toggleInspector}>
      <svg width="19" height="19" viewBox="0 0 24 24" aria-hidden="true"><path d="M5.5 4h13A2.5 2.5 0 0 1 21 6.5v11a2.5 2.5 0 0 1-2.5 2.5h-13A2.5 2.5 0 0 1 3 17.5v-11A2.5 2.5 0 0 1 5.5 4zM15 4v16" /></svg>
    </button>
  </header>

  {#if error}
    <p class="error" role="alert">{error}</p>
  {/if}

  <div class="main">
    <nav aria-label="Outils">
      {#each RAIL as group, index (index)}
        {#if index}<span class="rule"></span>{/if}
        {#each group as entry (entry)}
          {#if entry === "shapes"}
            <button class="tool more" class:active={inLibrary} aria-pressed={inLibrary} aria-expanded={panel} aria-label="Formes et bulles" title="Formes et bulles (F){inLibrary ? ` : ${LABELS[tool]}` : ''}" disabled={!ready} onclick={() => (panel = !panel)}>
              <Icon name={inLibrary ? tool : "shapes"} />
            </button>
          {:else}
            <button class="tool" class:active={tool === entry} aria-pressed={tool === entry} aria-label={LABELS[entry]} title="{LABELS[entry]}{KEYS[entry] ? ` (${KEYS[entry]})` : ''}" disabled={!ready} onclick={() => choose(entry)}>
              <Icon name={entry} />
            </button>
          {/if}
        {/each}
      {/each}
    </nav>

    <div class="workspace" class:drawing={tool !== "select"}>
      <div class="canvas" bind:this={container}></div>
      {#if editing}
        <textarea bind:this={textarea} aria-label="Texte" style={textStyle(editing)} value={editing.item.text} spellcheck="false"
          oninput={(e) => typed(e.currentTarget.value)}
          onblur={(e) => {
            // Un réglage dans l'inspecteur valide la saisie ; le texte reste sélectionné.
            if (e.currentTarget.isConnected) commitText();
          }}
          onkeydown={(e) => {
            if (e.key === "Escape" || (e.key === "Enter" && (e.metaKey || e.ctrlKey))) {
              // La touche ne doit pas aussi désélectionner le texte validé.
              e.stopPropagation();
              commitText();
            }
          }}></textarea>
      {/if}

      {#if floating && selection.length}
        <div class="floating" role="toolbar" aria-label="Objet" tabindex="-1" style="left:{floating.x}px;top:{floating.y}px" onmousedown={(e) => (e.target as HTMLElement).closest("button") && e.preventDefault()}>
          <button aria-label="Dupliquer la sélection" title="Dupliquer (⌘D)" onclick={duplicate}><Icon name="duplicate" size={16} /></button>
          {#if selection.length === 1 && hasText(selection[0]!)}
            <button aria-label="Modifier le texte" title="Modifier le texte (double-clic)" onclick={() => { const item = selection[0]!; if (hasText(item)) startText(item, false); }}><Icon name="edit" size={16} /></button>
          {/if}
          {#if primary}
            <span class="rule"></span>
            <button aria-label="Couleur" aria-expanded={palette} onclick={() => (palette = !palette)}><span class="dot" style:background={style[primary]}></span></button>
          {/if}
          <button class="danger" aria-label="Supprimer la sélection" title="Supprimer (⌫)" onclick={remove}><Icon name="trash" size={16} /></button>
          {#if palette && primary}
            <div class="palette">
              <Swatches value={style[primary]} nullable={primary !== "textColor"} pick={(color) => { palette = false; setStyle({ [primary!]: color }); }} />
            </div>
          {/if}
        </div>
      {/if}

      {#if placed && ready && !readOnly && !zoning && tool !== "crop" && !editing && (trim || !selection.length)}
        <CropFrame area={placed.area} at={placed.at} zoom={placed.zoom} box={trim} change={(box) => (trim = box)} />
      {/if}
      {#if trim}
        <div class="trim" role="toolbar" aria-label="Recadrage">
          <button class="primary" onclick={applyTrim}>Recadrer ⌘S</button>
          <button onclick={() => (trim = null)}>Annuler</button>
          <span>{trim.width} × {trim.height} px</span>
        </div>
      {/if}

      {#if panel}
        <ShapePanel {tool} pick={choose} />
      {/if}

      {#if zoning}
        <div class="zoning" role="application" aria-label="Tracez la zone à lire" onpointerdown={zoneStart} onpointermove={zoneMove} onpointerup={zoneEnd}>
          {#if zoning.box}
            <div style="left:{zoning.box.x}px;top:{zoning.box.y}px;width:{zoning.box.width}px;height:{zoning.box.height}px"></div>
          {/if}
          <span>Tracez la zone à lire · Échap pour annuler</span>
        </div>
      {/if}

      {#if reading}
        {#key reading}
          <TextPanel source={reading.source} zone={reading.zone} close={() => (reading = null)} />
        {/key}
      {/if}

      <span class="dimensions">{size.width} × {size.height} px</span>
      <div class="zoom">
        <button aria-label="Zoom arrière" disabled={!ready} onclick={() => zoomTo(zoom / 1.25)}><Icon name="minus" size={16} /></button>
        <button class="level" title="Ajuster à la fenêtre (⌘0)" disabled={!ready} onclick={fit}>{Math.round(zoom * 100)} %</button>
        <button aria-label="Zoom avant" disabled={!ready} onclick={() => zoomTo(zoom * 1.25)}><Icon name="plus" size={16} /></button>
      </div>
    </div>

    {#if inspecting}
      <Inspector {kind} {frame} count={selection.length} {fields} {style} {extras} {items} selected={selection.map((i) => i.id)} {cropped}
        {preset} {applyPreset} favorites={shownFavorites} {canSave} {saveFavorite} {applyFavorite} forgetFavorite={(id) => keep(favorites.filter((f) => f.id !== id))} {setStyle} {setExtra} {setVariant} {duplicate} {remove} {uncrop} {pickLayer}
        shiftLayer={(id, by) => commit(shifted(history.present.items, id, by))} />
    {/if}
  </div>
</div>

<style>
  .drag {
    padding: 7px 12px;
    border: 1px dashed rgb(var(--ink) / 25%);
    border-radius: 9px;
    font-weight: 500;
    white-space: nowrap;
    cursor: grab;
    user-select: none;
    -webkit-user-select: none;
    -webkit-user-drag: element;
  }
  .drag.off {
    opacity: 0.35;
    cursor: default;
  }
  .zoning {
    position: absolute;
    inset: 0;
    z-index: 3;
    overflow: hidden;
    cursor: crosshair;
    touch-action: none;
  }
  .zoning div {
    position: absolute;
    border: 1px solid #fff;
    outline: 1px solid #0a84ff;
    background: rgb(10 132 255 / 18%);
  }
  .zoning span {
    position: absolute;
    top: 12px;
    left: 50%;
    padding: 6px 12px;
    border-radius: 8px;
    background: rgb(0 0 0 / 75%);
    color: #fff;
    white-space: nowrap;
    pointer-events: none;
    transform: translateX(-50%);
  }
  .trim {
    position: absolute;
    bottom: 56px;
    left: 50%;
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 8px 12px;
    border: 1px solid rgb(var(--ink) / 14%);
    border-radius: 10px;
    background: var(--control);
    box-shadow: 0 6px 20px var(--shadow);
    white-space: nowrap;
    transform: translateX(-50%);
  }
  .trim button {
    padding: 5px 12px;
    border: 0;
    border-radius: 6px;
    background: rgb(var(--ink) / 12%);
    color: inherit;
    font: inherit;
  }
  .trim button.primary {
    background: #0a84ff;
    color: #fff;
    font-weight: 600;
  }
  .trim span {
    opacity: 0.65;
  }
  :global(:root) {
    font: 13px -apple-system, BlinkMacSystemFont, "SF Pro Text", system-ui, sans-serif;
    -webkit-font-smoothing: antialiased;
  }
  :global(body) {
    margin: 0;
    background: var(--bg);
    color: var(--text);
    overflow: hidden;
    user-select: none;
    -webkit-user-select: none;
  }
  .editor {
    display: flex;
    flex: 1;
    flex-direction: column;
    min-height: 0;
  }
  header {
    display: flex;
    flex: none;
    align-items: center;
    gap: 8px;
    height: 52px;
    padding: 0 14px 0 16px;
    border-bottom: 1px solid rgb(var(--ink) / 6%);
  }
  .logo {
    flex: none;
  }
  .back {
    gap: 4px;
    padding: 0 12px 0 6px;
    color: var(--soft);
  }
  .back svg {
    fill: none;
    stroke: currentColor;
    stroke-width: 2;
    stroke-linecap: round;
    stroke-linejoin: round;
  }
  .title {
    overflow: hidden;
    color: var(--muted);
    font-weight: 600;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .status {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    color: var(--muted);
    text-align: right;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  button {
    display: flex;
    flex: none;
    align-items: center;
    justify-content: center;
    padding: 0;
    border: 0;
    border-radius: 9px;
    background: transparent;
    color: inherit;
    font: inherit;
    white-space: nowrap;
    cursor: pointer;
  }
  button:hover:enabled {
    background: rgb(var(--ink) / 8%);
  }
  button:disabled {
    opacity: 0.35;
    cursor: default;
  }
  .link {
    height: 34px;
    padding: 0 10px;
    color: var(--accent-text);
  }
  .square {
    width: 34px;
    height: 34px;
    color: var(--soft);
  }
  .side svg {
    fill: none;
    stroke: currentColor;
    stroke-width: 1.8;
    stroke-linecap: round;
    stroke-linejoin: round;
  }
  .side.on {
    background: rgb(10 132 255 / 22%);
    color: var(--accent-text);
  }
  .text,
  .secondary,
  .primary {
    gap: 7px;
    height: 34px;
    padding: 0 14px;
    font-size: 14px;
    font-weight: 500;
  }
  .secondary {
    border: 1px solid rgb(var(--ink) / 10%);
    background: var(--control);
    font-weight: 600;
  }
  .primary,
  .primary:hover:enabled {
    background: #0a6cd6;
    color: #fff;
    font-weight: 600;
  }
  .menu {
    position: relative;
  }
  .items {
    position: absolute;
    top: 40px;
    right: 0;
    z-index: 5;
    width: 220px;
    padding: 5px;
    border: 1px solid rgb(var(--ink) / 12%);
    border-radius: 12px;
    background: var(--popup);
    box-shadow: 0 14px 44px var(--shadow);
  }
  .items button {
    justify-content: space-between;
    box-sizing: border-box;
    width: 100%;
    height: 32px;
    padding: 0 10px;
  }
  .items p {
    margin: 4px 10px;
    color: var(--muted);
    font-size: 11px;
  }
  .hint {
    color: var(--muted);
  }
  .error {
    margin: 0;
    padding: 6px 16px;
    color: var(--danger);
  }
  .main {
    display: flex;
    flex: 1;
    min-height: 0;
  }
  nav {
    display: flex;
    flex: none;
    flex-direction: column;
    align-items: center;
    gap: 4px;
    box-sizing: border-box;
    width: 68px;
    padding: 10px 0;
    overflow-y: auto;
    border-right: 1px solid rgb(var(--ink) / 6%);
    background: var(--panel);
  }
  .rule {
    flex: none;
    width: 30px;
    height: 1px;
    margin: 3px 0;
    background: rgb(var(--ink) / 14%);
  }
  .tool {
    position: relative;
    width: 44px;
    height: 40px;
    border-radius: 11px;
    color: var(--soft);
  }
  .tool.active,
  .tool.active:hover:enabled {
    background: #0a6cd6;
    color: #fff;
  }
  .more::after {
    position: absolute;
    right: 6px;
    bottom: 6px;
    border: 3.5px solid transparent;
    border-right-color: currentColor;
    border-bottom-color: currentColor;
    opacity: 0.75;
    content: "";
  }
  .workspace {
    position: relative;
    flex: 1;
    min-width: 0;
    overflow: hidden;
    background: var(--canvas);
  }
  .drawing {
    cursor: crosshair;
  }
  .canvas {
    position: absolute;
    inset: 0;
  }
  textarea {
    position: absolute;
    box-sizing: border-box;
    padding: 0;
    border: 0;
    border-radius: 4px;
    outline: 1px dashed #3d8fe6;
    background: transparent;
    line-height: 1;
    white-space: pre;
    overflow: hidden;
    resize: none;
  }
  .floating,
  .zoom {
    position: absolute;
    display: flex;
    align-items: center;
    gap: 2px;
    padding: 4px;
    border: 1px solid rgb(var(--ink) / 12%);
    border-radius: 11px;
    background: var(--popup);
    box-shadow: 0 8px 22px var(--shadow);
    cursor: default;
  }
  .floating {
    z-index: 2;
  }
  .floating button,
  .zoom button {
    width: 30px;
    height: 30px;
    border-radius: 8px;
    color: var(--soft);
  }
  .floating .rule {
    width: 1px;
    height: 18px;
    margin: 0 2px;
  }
  .floating .danger {
    color: var(--danger);
  }
  .dot {
    width: 18px;
    height: 18px;
    border-radius: 50%;
    box-shadow: inset 0 0 0 1px rgb(128 128 128 / 60%);
  }
  .palette {
    position: absolute;
    top: 44px;
    left: 0;
  }
  .zoom {
    right: 16px;
    bottom: 12px;
    padding: 3px;
  }
  .zoom .level {
    width: auto;
    min-width: 56px;
    font-weight: 600;
  }
  .dimensions {
    position: absolute;
    bottom: 22px;
    left: 18px;
    color: var(--muted);
    font-size: 12px;
    pointer-events: none;
  }
</style>
