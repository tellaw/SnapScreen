<script lang="ts">
  import { shortcutText, type Shortcuts } from "../lib/shortcuts";
  import { invoke } from "@tauri-apps/api/core";
  import { listen } from "@tauri-apps/api/event";
  import { onMount } from "svelte";
  import { emptyDoc, parseDoc } from "../editor/model/document";
  import { exportName } from "../editor/model/filename";
  import { FORMATS, copyImage, exportImage, flatten, loadImage, type Format } from "../editor/output";
  import Details, { type Edits } from "./Details.svelte";
  import { KINDS, folderName, matches, noFilters, sortFolders, type Capture } from "./filter";
  import Folders from "./Folders.svelte";
  import Thumbnail from "./Thumbnail.svelte";

  const CAPTURE = "application/x-snapscreen-capture";

  let captures = $state<Capture[] | null>(null);
  let folders = $state<string[]>([]);
  let picker: HTMLInputElement;
  let dropping = $state(false);
  let importing = $state(false);
  let error = $state("");
  let notice = $state<{ text: string; file?: string } | null>(null);
  let timer: ReturnType<typeof setTimeout> | undefined;
  let busy = $state(false);

  function announce(text: string, file?: string) {
    notice = { text, file };
    clearTimeout(timer);
    timer = setTimeout(() => (notice = null), 5000);
  }

  /** Copie ou exporte la capture avec ses annotations. */
  async function output(capture: Capture, format: Format | "clipboard") {
    if (busy) return;
    busy = true;
    try {
      const { name } = capture;
      const { image, release } = await loadImage(await invoke<ArrayBuffer>("capture_image", { name }));
      try {
        const json = await invoke<string | null>("capture_document", { name });
        const png = await flatten(image, json ? parseDoc(json) : emptyDoc());
        if (format === "clipboard") {
          await copyImage(png);
          announce("Image copiée");
        } else {
          const file = await exportImage(png, format, exportName(capture.title, capture.created_at));
          announce(`Enregistrée dans Téléchargements : ${file}`, file);
        }
        error = "";
      } finally {
        release();
      }
    } catch (e) {
      error = String(e);
    } finally {
      busy = false;
    }
  }
  let filters = $state(noFilters());
  let now = $state(Date.now());
  let renaming = $state<{ name: string; title: string } | null>(null);
  let search: HTMLInputElement | undefined = $state();
  let detailed = $state.raw<Capture | null>(null);

  const shown = $derived(new Set((captures ?? []).filter((c) => matches(c, filters, now)).map((c) => c.name)));
  const here = $derived((captures ?? []).filter((c) => matches(c, { ...noFilters(), folder: filters.folder }, now)).length);
  const apps = $derived([...new Set((captures ?? []).flatMap((c) => c.app ?? []))].sort((a, b) => a.localeCompare(b, "fr")));
  const tags = $derived([...new Set((captures ?? []).flatMap((c) => c.tags))].sort((a, b) => a.localeCompare(b, "fr")));
  // Le dossier choisi n'est pas un critère à effacer : c'est l'endroit où l'on est.
  const filtering = $derived(JSON.stringify({ ...filters, folder: null }) !== JSON.stringify(noFilters()));
  const reset = () => (filters = { ...noFilters(), folder: filters.folder });

  async function save(capture: Capture, change: Partial<Edits>) {
    const edits: Edits = {
      title: capture.title ?? "",
      description: capture.description ?? "",
      tags: [...capture.tags],
      favorite: capture.favorite,
      ...change,
    };
    await invoke("describe_capture", { name: capture.name, edits });
    await refresh();
    // Une étiquette qui n'existe plus ne doit pas laisser la liste vide sans explication.
    if (filters.tag && !tags.includes(filters.tag)) filters.tag = "";
  }

  const describe = (capture: Capture, change: Partial<Edits>) => save(capture, change).catch((e) => (error = String(e)));

  function rename(capture: Capture) {
    if (renaming?.name !== capture.name) return;
    const { title } = renaming;
    renaming = null;
    if (title.trim() !== (capture.title ?? "")) void describe(capture, { title });
  }

  /** La valeur liée est posée après le montage : on sélectionne ensuite. */
  const focus = (node: HTMLInputElement) =>
    queueMicrotask(() => {
      node.focus();
      node.select();
    });

  // SnapScreen n'a pas de menu en haut de l'écran : ses commandes sont ici.
  const CAPTURES = [
    { mode: "region", label: "Zone", title: "Capturer une zone" },
    { mode: "window", label: "Fenêtre", title: "Capturer une fenêtre" },
    { mode: "screen", label: "Écran", title: "Capturer l'écran" },
    { mode: "scroll", label: "Défilement", title: "Capture avec défilement" },
    { mode: "repeat", label: "Répéter la dernière", title: "Répéter la dernière capture" },
  ] as const;
  let shortcuts = $state<Shortcuts | null>(null);
  let menu = $state<"capture" | "more" | "about" | null>(null);
  let about = $state<{ version: string; development: boolean } | null>(null);

  function toggle(which: "capture" | "more" | "about") {
    if (which === "about" && !about) {
      invoke<{ version: string; development: boolean }>("about").then((a) => (about = a), (e) => (error = String(e)));
    }
    menu = menu === which ? null : which;
  }

  function capture(mode: (typeof CAPTURES)[number]["mode"]) {
    menu = null;
    invoke("new_capture", { mode }).catch((e) => (error = String(e)));
  }

  function act(command: string) {
    menu = null;
    invoke(command).catch((e) => (error = String(e)));
  }

  function key(e: KeyboardEvent) {
    if (e.key === "Escape" && menu) {
      e.preventDefault();
      menu = null;
      return;
    }
    if (!(e.metaKey || e.ctrlKey) || e.shiftKey || e.altKey) return;
    const shortcut = e.key.toLowerCase();
    if (shortcut === "f") {
      e.preventDefault();
      search?.select();
    } else if (shortcut === "n") {
      e.preventDefault();
      capture("region");
    } else if (shortcut === "o") {
      e.preventDefault();
      if (!importing) picker.click();
    } else if (shortcut === ",") {
      e.preventDefault();
      act("show_preferences");
    } else if (shortcut === "q") {
      e.preventDefault();
      act("quit_app");
    }
  }

  /** Un clic ailleurs ferme le menu ouvert. */
  function outside(e: PointerEvent) {
    if (menu && !(e.target as Element).closest(".menu")) menu = null;
  }

  const date = new Intl.DateTimeFormat("fr", { dateStyle: "medium", timeStyle: "short" });

  async function refresh() {
    try {
      [captures, folders] = await Promise.all([invoke<Capture[]>("list_captures"), invoke<string[]>("list_folders")]);
      now = Date.now();
      error = "";
    } catch (e) {
      error = String(e);
    }
  }

  async function run(command: string, name: string) {
    try {
      await invoke(command, { name });
      error = "";
    } catch (e) {
      error = String(e);
      await refresh();
    }
  }

  /** Exécute une commande de rangement puis rafraîchit. */
  async function arrange<T>(command: string, args: Record<string, unknown>): Promise<T | undefined> {
    try {
      const result = await invoke<T>(command, args);
      await refresh();
      return result;
    } catch (e) {
      error = String(e);
    }
  }

  const move = (name: string, folder: string) => arrange("move_capture", { name, folder: folder || null });
  async function createFolder(path: string) {
    const created = await arrange<string>("create_folder", { path });
    if (created) filters.folder = created;
  }
  async function renameFolder(from: string, to: string) {
    const renamed = await arrange<string>("rename_folder", { from, to });
    const open = filters.folder;
    if (renamed && open && (open === from || open.startsWith(`${from}/`))) filters.folder = renamed + open.slice(from.length);
  }
  async function removeFolder(path: string) {
    await arrange("delete_folder", { path });
    filters.folder = path.includes("/") ? path.slice(0, path.lastIndexOf("/")) : null;
  }

  /** Copie des images venues d'ailleurs dans le dossier affiché. */
  async function importFiles(files: File[]) {
    if (!files.length || importing) return;
    importing = true;
    const folder = filters.folder ?? "";
    let done = 0;
    const refused: string[] = [];
    for (const file of files) {
      try {
        const headers = { name: encodeURIComponent(file.name), folder: encodeURIComponent(folder) };
        await invoke("import_image", new Uint8Array(await file.arrayBuffer()), { headers });
        done++;
      } catch (e) {
        refused.push(`${file.name} : ${e}`);
      }
    }
    importing = false;
    // Une recherche en cours cacherait les images arrivées.
    reset();
    await refresh();
    if (done) announce(`${done} image${done > 1 ? "s importées" : " importée"}${folder ? ` dans ${folderName(folder)}` : ""}`);
    if (refused.length) error = `Non importé — ${refused.join(" ; ")}`;
  }

  const external = (e: DragEvent) => !!e.dataTransfer?.types.includes("Files") && !e.dataTransfer.types.includes(CAPTURE);

  function dragover(e: DragEvent) {
    if (!external(e)) return;
    e.preventDefault();
    dropping = true;
  }

  function dropped(e: DragEvent) {
    // Sans cela, la page serait remplacée par le fichier déposé.
    e.preventDefault();
    const files = external(e);
    dropping = false;
    if (files) void importFiles([...e.dataTransfer!.files]);
  }

  onMount(() => {
    invoke<{ shortcuts: Shortcuts }>("get_settings").then((s) => (shortcuts = s.shortcuts), (e) => (error = String(e)));
    const changed = listen<Shortcuts>("shortcuts-changed", (e) => (shortcuts = e.payload));
    const unlisten = listen("library-changed", refresh);
    unlisten.then(refresh);
    return () => {
      void unlisten.then((stop) => stop());
      void changed.then((stop) => stop());
    };
  });
</script>

<!-- Le dossier peut avoir changé pendant que la fenêtre était en arrière-plan. -->
<svelte:window onfocus={refresh} onkeydown={key} onpointerdown={outside} ondragover={dragover} ondrop={dropped} ondragleave={(e) => !e.relatedTarget && (dropping = false)} />

<div class="layout">
<Folders {folders} captures={captures ?? []} selected={filters.folder} select={(f) => (filters.folder = f)} create={createFolder} rename={renameFolder} remove={removeFolder} drop={move} />

<main>
  <header>
    <h1>{filters.folder === null ? "Bibliothèque" : filters.folder === "" ? "Sans dossier" : filters.folder.replaceAll("/", " › ")}</h1>
    {#if captures}
      <span role="status">{filtering ? `${shown.size} sur ` : ""}{here} capture{here > 1 ? "s" : ""}</span>
    {/if}
    <div class="menu new">
      <button aria-haspopup="menu" aria-expanded={menu === "capture"} onclick={() => toggle("capture")}>Nouvelle capture ▾</button>
      {#if menu === "capture"}
        <div class="items" role="menu">
          {#each CAPTURES as c (c.mode)}
            <button role="menuitem" onclick={() => capture(c.mode)}><span>{c.label}</span><span class="hint">{shortcutText(shortcuts?.[c.mode]) || (c.mode === "region" ? "⌘N" : "")}</span></button>
          {/each}
        </div>
      {/if}
    </div>
    <button disabled={importing} title="Importer des images (⌘O)" onclick={() => picker.click()}>{importing ? "Import…" : "Importer des images…"}</button>
    <input bind:this={picker} type="file" accept="image/png,image/jpeg,image/webp,image/gif,image/bmp,image/tiff" multiple hidden
      onchange={(e) => {
        const files = [...(e.currentTarget.files ?? [])];
        e.currentTarget.value = "";
        void importFiles(files);
      }} />
    <div class="menu">
      <button aria-label="Plus d'actions" title="Plus d'actions" aria-haspopup="menu" aria-expanded={menu === "more"} onclick={() => toggle("more")}>⋯</button>
      {#if menu === "more"}
        <div class="items right" role="menu">
          <button role="menuitem" onclick={() => act("show_preferences")}><span>Réglages…</span><span class="hint">⌘,</span></button>
          <button role="menuitem" onclick={() => act("open_library_folder")}><span>Ouvrir le dossier des captures</span></button>
          <hr />
          <button role="menuitem" onclick={() => act("quit_app")}><span>Quitter SnapScreen</span><span class="hint">⌘Q</span></button>
        </div>
      {/if}
    </div>
    <div class="menu">
      <button aria-label="À propos et raccourcis" title="À propos et raccourcis" aria-expanded={menu === "about"} onclick={() => toggle("about")}>?</button>
      {#if menu === "about"}
        <div class="items right about" role="dialog" aria-label="À propos de SnapScreen">
          <strong>SnapScreen</strong>
          <span class="release">
            {about ? `Version ${about.version}${about.development ? " · développement" : ""}` : "…"}
          </span>
          <hr />
          <dl>
            {#each CAPTURES as c (c.mode)}
              {#if shortcuts?.[c.mode].keys}<dt>{shortcutText(shortcuts[c.mode])}</dt><dd>{c.title}</dd>{/if}
            {/each}
            <dt>⌘N</dt><dd>Nouvelle capture de zone</dd>
            <dt>⌘O</dt><dd>Importer des images</dd>
            <dt>⌘F</dt><dd>Rechercher</dd>
          </dl>
        </div>
      {/if}
    </div>
  </header>

  {#if captures?.length}
    <div class="filters" role="search">
      <input type="search" bind:this={search} bind:value={filters.text} placeholder="Rechercher : nom, étiquette, description, date…" aria-label="Rechercher" />
      <select bind:value={filters.days} aria-label="Période">
        <option value={0}>Toutes les dates</option>
        <option value={1}>Aujourd'hui</option>
        <option value={7}>7 derniers jours</option>
        <option value={30}>30 derniers jours</option>
      </select>
      <select bind:value={filters.kind} aria-label="Type">
        <option value="">Tous les types</option>
        {#each Object.entries(KINDS) as [kind, label] (kind)}
          <option value={kind}>{label}</option>
        {/each}
      </select>
      {#if apps.length}
        <select bind:value={filters.app} aria-label="Application">
          <option value="">Toutes les applications</option>
          {#each apps as app (app)}
            <option value={app}>{app}</option>
          {/each}
        </select>
      {/if}
      {#if tags.length}
        <select bind:value={filters.tag} aria-label="Étiquette">
          <option value="">Toutes les étiquettes</option>
          {#each tags as tag (tag)}
            <option value={tag}>{tag}</option>
          {/each}
        </select>
      {/if}
      <button aria-pressed={filters.favorites} class:active={filters.favorites} onclick={() => (filters.favorites = !filters.favorites)}>★ Favoris</button>
      {#if filtering}
        <button onclick={reset}>Effacer</button>
      {/if}
    </div>
  {/if}

  {#if error}
    <p class="error" role="alert">{error}</p>
  {/if}

  {#if captures?.length === 0}
    <p>Aucune capture pour l'instant. Appuyez sur Ctrl+Maj+1 pour en faire une, ou déposez des images ici.</p>
  {:else if captures}
    {#if !shown.size}
      <p>{filtering ? "Aucune capture ne correspond à ces critères." : "Ce dossier est vide. Glissez-y une capture, ou déposez des images ici."}</p>
    {/if}
    <ul>
      {#each captures as capture (capture.name)}
        {@const when = date.format(capture.created_at)}
        <!-- Masquées plutôt que retirées : les vignettes ne sont pas recalculées. -->
        <li hidden={!shown.has(capture.name)} draggable={renaming?.name !== capture.name}
          ondragstart={(e) => {
            e.dataTransfer?.clearData();
            e.dataTransfer?.setData(CAPTURE, capture.name);
          }}>
          <button class="preview" aria-label="Ouvrir la capture du {when}" onclick={() => run("open_capture", capture.name)}>
            <!-- Recalculée quand les dimensions changent, après un recadrage. -->
            {#key `${capture.width}x${capture.height}`}
              <Thumbnail name={capture.name} />
            {/key}
          </button>
          <div class="title">
            <button class="star" class:on={capture.favorite} aria-pressed={capture.favorite} aria-label="Favori" title="Favori" onclick={() => describe(capture, { favorite: !capture.favorite })}>{capture.favorite ? "★" : "☆"}</button>
            {#if renaming?.name === capture.name}
              <input use:focus bind:value={renaming.title} aria-label="Nom de la capture" maxlength="200"
                onblur={() => rename(capture)}
                onkeydown={(e) => {
                  if (e.key === "Enter") rename(capture);
                  else if (e.key === "Escape") renaming = null;
                }} />
            {:else}
              <button class="name" class:empty={!capture.title} title="Renommer" onclick={() => (renaming = { name: capture.name, title: capture.title ?? "" })}>{capture.title ?? "Ajouter un nom"}</button>
            {/if}
          </div>
          <p>{when}<small>{capture.width} × {capture.height}</small></p>
          {#if capture.kind}
            <p class="origin"><small>{KINDS[capture.kind]}{capture.app ? ` · ${capture.app}` : ""}</small></p>
          {/if}
          {#if capture.description}
            <p class="description" title={capture.description}>{capture.description}</p>
          {/if}
          {#if capture.tags.length}
            <div class="tags">
              {#each capture.tags as tag (tag)}
                <button aria-pressed={filters.tag === tag} title="Filtrer par cette étiquette" onclick={() => (filters.tag = filters.tag === tag ? "" : tag)}>{tag}</button>
              {/each}
            </div>
          {/if}
          <div class="actions quick">
            <button class="copy" disabled={busy} onclick={() => output(capture, "clipboard")}>Copier</button>
            {#each FORMATS as format (format.id)}
              <button disabled={busy} title="Enregistrer en {format.label} dans Téléchargements" onclick={() => output(capture, format.id)}>↓ {format.label}</button>
            {/each}
          </div>
          <div class="actions">
            <button onclick={() => run("open_capture", capture.name)}>Ouvrir</button>
            <button onclick={() => (detailed = capture)}>Détails…</button>
            <button onclick={() => run("reveal_capture", capture.name)}>Finder</button>
            <button onclick={() => run("trash_capture", capture.name)}>Corbeille</button>
          </div>
          {#if folders.length}
            <select class="folder" aria-label="Dossier de la capture" value={capture.folder ?? ""} onchange={(e) => move(capture.name, e.currentTarget.value)}>
              <option value="">Sans dossier</option>
              {#each sortFolders(folders) as folder (folder)}
                <option value={folder}>📁 {folder.replaceAll("/", " › ")}</option>
              {/each}
            </select>
          {/if}
        </li>
      {/each}
    </ul>
  {/if}
  {#if notice}
    <div class="notice" role="status">
      {notice.text}
      {#if notice.file}
        {@const file = notice.file}
        <button onclick={() => invoke("reveal_export", { name: file }).catch((e) => (error = String(e)))}>Afficher</button>
      {/if}
    </div>
  {/if}
  {#if dropping}
    <div class="dropzone">Déposez pour importer{filters.folder ? ` dans ${folderName(filters.folder)}` : ""}</div>
  {/if}
</main>
</div>

{#if detailed}
  {@const capture = detailed}
  <Details {capture} known={tags} save={(edits) => save(capture, edits)} close={() => (detailed = null)} />
{/if}

<style>
  :global(:root) {
    color-scheme: light dark;
    font: 13px system-ui, sans-serif;
  }
  :global(body) {
    margin: 0;
    background: Canvas;
    color: CanvasText;
  }
  .layout {
    display: flex;
    height: 100vh;
  }
  main {
    flex: 1;
    min-width: 0;
    padding: 16px;
    overflow-y: auto;
  }
  .folder {
    width: 100%;
    margin-top: 6px;
  }
  .dropzone {
    position: fixed;
    inset: 8px;
    display: flex;
    align-items: center;
    justify-content: center;
    border: 3px dashed #0090ff;
    border-radius: 14px;
    background: color-mix(in srgb, #0090ff 18%, transparent);
    font-size: 18px;
    font-weight: 600;
    pointer-events: none;
  }
  header {
    display: flex;
    align-items: baseline;
    gap: 12px;
    margin-bottom: 16px;
  }
  .new {
    margin-left: auto;
  }
  .menu {
    position: relative;
  }
  .items {
    position: absolute;
    z-index: 10;
    top: calc(100% + 4px);
    left: 0;
    display: flex;
    flex-direction: column;
    min-width: 200px;
    padding: 4px;
    border: 1px solid color-mix(in srgb, CanvasText 15%, transparent);
    border-radius: 8px;
    background: Canvas;
    box-shadow: 0 8px 24px rgb(0 0 0 / 25%);
  }
  .items.right {
    right: 0;
    left: auto;
  }
  .items button {
    display: flex;
    justify-content: space-between;
    gap: 16px;
    padding: 6px 10px;
    border: 0;
    border-radius: 5px;
    background: none;
    color: CanvasText;
    font: inherit;
    text-align: left;
    white-space: nowrap;
  }
  .items button:hover {
    background: #0a84ff;
    color: white;
  }
  .items .hint {
    opacity: 0.6;
  }
  .about {
    gap: 2px;
    min-width: 290px;
    padding: 12px 14px;
  }
  .about .release {
    opacity: 0.7;
  }
  .about dl {
    display: grid;
    grid-template-columns: auto 1fr;
    gap: 6px 12px;
    margin: 0;
  }
  .about dt {
    font-variant-numeric: tabular-nums;
    white-space: nowrap;
    opacity: 0.7;
  }
  .about dd {
    margin: 0;
  }
  .items hr {
    width: 100%;
    margin: 4px 0;
    border: 0;
    border-top: 1px solid color-mix(in srgb, CanvasText 15%, transparent);
  }
  header {
    flex-wrap: wrap;
  }
  h1 {
    margin: 0;
    font-size: 18px;
  }
  header span,
  small {
    opacity: 0.6;
  }
  .filters {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
    margin-bottom: 16px;
  }
  .filters input {
    flex: 1;
    min-width: 200px;
    padding: 4px 8px;
    font: inherit;
  }
  .filters .active {
    background: #0070d6;
    color: #fff;
  }
  .title {
    display: flex;
    align-items: center;
    gap: 4px;
    margin-top: 6px;
  }
  .title input {
    flex: 1;
    min-width: 0;
    font: inherit;
  }
  .star,
  .name {
    padding: 2px 4px;
    border: 0;
    background: transparent;
    color: inherit;
    font: inherit;
    cursor: pointer;
  }
  .star.on {
    color: #f5a623;
  }
  .name {
    overflow: hidden;
    font-weight: 600;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .name.empty {
    font-weight: normal;
    opacity: 0.45;
  }
  li .origin {
    margin-top: -4px;
  }
  .error {
    color: #e5484d;
  }
  ul {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(220px, 1fr));
    gap: 16px;
    margin: 0;
    padding: 0;
    list-style: none;
  }
  li {
    min-width: 0;
  }
  .preview {
    display: block;
    width: 100%;
    aspect-ratio: 3 / 2;
    padding: 6px;
    border: 1px solid color-mix(in srgb, CanvasText 15%, transparent);
    border-radius: 8px;
    background: color-mix(in srgb, CanvasText 5%, transparent);
    cursor: pointer;
  }
  li p {
    display: flex;
    justify-content: space-between;
    gap: 8px;
    margin: 6px 0;
  }
  li .description {
    display: -webkit-box;
    overflow: hidden;
    -webkit-box-orient: vertical;
    -webkit-line-clamp: 2;
    line-clamp: 2;
    white-space: pre-line;
  }
  .tags {
    display: flex;
    flex-wrap: wrap;
    gap: 4px;
    margin-bottom: 6px;
  }
  .tags button {
    padding: 1px 9px;
    border: 0;
    border-radius: 99px;
    background: color-mix(in srgb, #0090ff 20%, transparent);
    color: inherit;
    font: inherit;
    cursor: pointer;
  }
  .tags button[aria-pressed="true"] {
    background: #0070d6;
    color: #fff;
  }
  .quick {
    margin-bottom: 6px;
  }
  .quick .copy {
    font-weight: 600;
  }
  .notice {
    position: fixed;
    bottom: 16px;
    left: 50%;
    display: flex;
    align-items: center;
    gap: 12px;
    max-width: calc(100vw - 32px);
    padding: 8px 14px;
    border-radius: 8px;
    background: #1c1c1e;
    color: #fff;
    box-shadow: 0 4px 16px rgb(0 0 0 / 30%);
    transform: translateX(-50%);
  }
  .actions {
    flex-wrap: wrap;
    display: flex;
    gap: 6px;
  }
</style>
