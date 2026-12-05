<script lang="ts">
  import { onMenu } from "../lib/menu";
  import { shortcutText, type Shortcuts } from "../lib/shortcuts";
  import { invoke } from "@tauri-apps/api/core";
  import { listen } from "@tauri-apps/api/event";
  import { onMount } from "svelte";
  import { emptyDoc, parseDoc } from "../editor/model/document";
  import { exportName } from "../editor/model/filename";
  import { FORMATS, copyImage, exportImage, flatten, loadImage, type Format } from "../editor/output";
  import Details from "./Details.svelte";
  import { KINDS, VIEWS, folderName, matches, noFilters, sortFolders, type Capture, type Edits, type View } from "./filter";
  import Icon from "./Icon.svelte";
  import Sidebar from "./Sidebar.svelte";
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
  let search: HTMLInputElement | undefined = $state();
  /** Capture désignée, montrée dans le panneau de détails. */
  let chosen = $state("");
  let exporting = $state("");
  let sidebar = $state(localStorage.getItem("sidebar") !== "closed");
  let details = $state(localStorage.getItem("details") !== "closed");

  const shown = $derived(new Set((captures ?? []).filter((c) => matches(c, filters, now)).map((c) => c.name)));
  /** Où l'on est : une vue ou un dossier. Ce n'est pas un critère à effacer. */
  const place = () => ({ view: filters.view, folder: filters.folder });
  const here = $derived((captures ?? []).filter((c) => matches(c, { ...noFilters(), ...place() }, now)).length);
  const apps = $derived([...new Set((captures ?? []).flatMap((c) => c.app ?? []))].sort((a, b) => a.localeCompare(b, "fr")));
  const tags = $derived([...new Set((captures ?? []).flatMap((c) => c.tags))].sort((a, b) => a.localeCompare(b, "fr")));
  const filtering = $derived(JSON.stringify({ ...filters, view: "all", folder: null }) !== JSON.stringify(noFilters()));
  const reset = () => (filters = { ...noFilters(), ...place() });
  const selected = $derived((captures ?? []).find((c) => c.name === chosen && shown.has(c.name)) ?? (captures ?? []).find((c) => shown.has(c.name)));
  const heading = $derived(
    filters.folder === null ? VIEWS.find((v) => v.id === filters.view)!.label : filters.folder === "" ? "Sans dossier" : filters.folder.replaceAll("/", " › "),
  );

  const showView = (view: View) => (filters = { ...filters, view, folder: null, app: view === "all" ? "" : filters.app });
  const showFolder = (folder: string) => (filters = { ...filters, view: "all", folder });
  const pickApp = (app: string) => (filters.app = filters.app === app ? "" : app);

  function toggleSidebar(open = !sidebar) {
    sidebar = open;
    localStorage.setItem("sidebar", open ? "open" : "closed");
  }

  function toggleDetails() {
    details = !details;
    localStorage.setItem("details", details ? "open" : "closed");
  }

  /** En file : chaque écriture part de ce que la précédente a enregistré. */
  let saving: Promise<unknown> = Promise.resolve();

  async function save(name: string, change: Partial<Edits>) {
    const capture = captures?.find((c) => c.name === name);
    if (!capture) return;
    const edits: Edits = {
      title: capture.title ?? "",
      description: capture.description ?? "",
      tags: [...capture.tags],
      favorite: capture.favorite,
      ...change,
    };
    await invoke("describe_capture", { name, edits });
    await refresh();
    // Une étiquette qui n'existe plus ne doit pas laisser la liste vide sans explication.
    if (filters.tag && !tags.includes(filters.tag)) filters.tag = "";
  }

  const describe = (name: string, change: Partial<Edits>) => (saving = saving.then(() => save(name, change)).catch((e) => (error = String(e))));

  // Le menu en haut de l'écran n'est là qu'avec le Dock : les commandes sont aussi ici.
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
    if (e.key === "Escape" && (menu || exporting)) {
      e.preventDefault();
      menu = null;
      exporting = "";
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

  /** Exécute une entrée du menu en haut de l'écran. */
  function command(action: string) {
    menu = null;
    exporting = "";
    if (action === "import") return void (importing || picker.click());
    if (action === "search") return search?.select();
    if (action === "sidebar") return toggleSidebar();
    if (action === "panel") return toggleDetails();
    // Le reste porte sur la capture désignée.
    const capture = selected;
    if (!capture) return;
    if (action === "copy") void output(capture, "clipboard");
    else if (action.startsWith("export-")) void output(capture, action.slice(7) as Format);
    else if (action === "open") void run("open_capture", capture.name);
    else if (action === "reveal") void run("reveal_capture", capture.name);
    else if (action === "trash") void run("trash_capture", capture.name);
    else if (action === "favorite") void describe(capture.name, { favorite: !capture.favorite });
  }

  /** Un clic ailleurs ferme le menu ouvert. */
  function outside(e: PointerEvent) {
    if ((e.target as Element).closest(".menu")) return;
    menu = null;
    exporting = "";
  }

  const date = new Intl.DateTimeFormat("fr", { dateStyle: "medium", timeStyle: "short" });

  /** « Fenêtre · Safari · 800 × 600 » */
  const origin = (c: Capture) => [c.kind && KINDS[c.kind], c.app, `${c.width} × ${c.height}`].filter(Boolean).join(" · ");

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
    if (created) showFolder(created);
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
    // Une recherche ou une vue en cours cacherait les images arrivées.
    filters = { ...noFilters(), folder: filters.folder };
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
    const stopMenu = onMenu(command);
    return () => {
      stopMenu();
      void unlisten.then((stop) => stop());
      void changed.then((stop) => stop());
    };
  });
</script>

<!-- Le dossier peut avoir changé pendant que la fenêtre était en arrière-plan. -->
<svelte:window onfocus={refresh} onkeydown={key} onpointerdown={outside} ondragover={dragover} ondrop={dropped} ondragleave={(e) => !e.relatedTarget && (dropping = false)} />

<div class="layout">
  <Sidebar open={sidebar} expand={() => toggleSidebar(true)} {folders} captures={captures ?? []} {now} view={filters.view} selected={filters.folder} app={filters.app}
    show={showView} select={showFolder} {pickApp} create={createFolder} rename={renameFolder} remove={removeFolder} drop={move}>
    {#snippet newCapture()}
      <div class="menu new" class:rail={!sidebar}>
        <button class="primary" aria-haspopup="menu" aria-expanded={menu === "capture"} aria-label="Nouvelle capture" title="Nouvelle capture (⌘N)" onclick={() => toggle("capture")}>
          <Icon name="plus" size={sidebar ? 18 : 22} />
          {#if sidebar}<span>Nouvelle capture</span><Icon name="down" size={15} />{/if}
        </button>
        {#if menu === "capture"}
          <div class="items" role="menu">
            {#each CAPTURES as c (c.mode)}
              <button role="menuitem" onclick={() => capture(c.mode)}><span>{c.label}</span><span class="hint">{shortcutText(shortcuts?.[c.mode]) || (c.mode === "region" ? "⌘N" : "")}</span></button>
            {/each}
          </div>
        {/if}
      </div>
    {/snippet}

    {#snippet footer()}
      <div class="foot" class:rail={!sidebar}>
        <button class="import" disabled={importing} aria-label="Importer des images" title="Importer des images (⌘O)" onclick={() => picker.click()}>
          <Icon name="import" size={sidebar ? 15 : 22} />
          {#if sidebar}{importing ? "Import…" : "Importer des images…"}{/if}
        </button>
        <div class="menu up">
          <button class="more" aria-label="Plus d'options" title="Plus d'options" aria-haspopup="menu" aria-expanded={menu === "more" || menu === "about"} onclick={() => toggle("more")}><Icon name="more" /></button>
          {#if menu === "more"}
            <div class="items" role="menu">
              <button role="menuitem" onclick={() => act("show_preferences")}><span>Réglages…</span><span class="hint">⌘,</span></button>
              <button role="menuitem" onclick={() => act("open_library_folder")}><span>Ouvrir le dossier des captures</span></button>
              <button role="menuitem" onclick={() => toggle("about")}><span>À propos et raccourcis</span></button>
              <hr />
              <button role="menuitem" onclick={() => act("quit_app")}><span>Quitter SnapScreen</span><span class="hint">⌘Q</span></button>
            </div>
          {:else if menu === "about"}
            <div class="items about" role="dialog" aria-label="À propos de SnapScreen">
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
      </div>
    {/snippet}
  </Sidebar>

  <input bind:this={picker} type="file" accept="image/png,image/jpeg,image/webp,image/gif,image/bmp,image/tiff" multiple hidden
    onchange={(e) => {
      const files = [...(e.currentTarget.files ?? [])];
      e.currentTarget.value = "";
      void importFiles(files);
    }} />

  <main>
    <header>
      <button class="toggle" aria-label="Afficher ou masquer la barre latérale" title="Barre latérale" aria-pressed={sidebar} onclick={() => toggleSidebar()}><Icon name="sidebar" size={20} /></button>
      <h1>{heading}</h1>
      {#if captures}
        <span class="count" role="status">{filtering ? `${shown.size} sur ` : ""}{here} capture{here > 1 ? "s" : ""}</span>
      {/if}
      <button class="toggle end" aria-label="Afficher ou masquer le panneau de détails" title="Détails" aria-pressed={details} onclick={toggleDetails}><Icon name="panel" size={20} /></button>
    </header>

    {#if captures?.length}
      <div class="filters" role="search">
        <label class="search">
          <Icon name="search" size={17} />
          <input type="search" bind:this={search} bind:value={filters.text} placeholder="Rechercher : nom, étiquette, date…" aria-label="Rechercher" />
        </label>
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
            <option value="">Applications</option>
            {#each apps as app (app)}
              <option value={app}>{app}</option>
            {/each}
          </select>
        {/if}
        {#if tags.length}
          <select bind:value={filters.tag} aria-label="Étiquette">
            <option value="">Étiquettes</option>
            {#each tags as tag (tag)}
              <option value={tag}>{tag}</option>
            {/each}
          </select>
        {/if}
        <button class="chip" aria-pressed={filters.favorites} onclick={() => (filters.favorites = !filters.favorites)}><Icon name="star" size={16} filled={filters.favorites} />Favoris</button>
        {#if filtering}
          <button class="chip" onclick={reset}>Effacer</button>
        {/if}
      </div>
    {/if}

    {#if error}
      <p class="error" role="alert">{error}</p>
    {/if}

    <div class="scroll">
      {#if captures?.length === 0}
        <p class="empty">Aucune capture pour l'instant. Appuyez sur Ctrl+Maj+1 pour en faire une, ou déposez des images ici.</p>
      {:else if captures}
        {#if !shown.size}
          <p class="empty">
            {filtering ? "Aucune capture ne correspond à ces critères." : filters.folder !== null ? "Ce dossier est vide. Glissez-y une capture, ou déposez des images ici." : "Aucune capture dans cette vue."}
          </p>
        {/if}
        <ul>
          {#each captures as capture (capture.name)}
            {@const when = date.format(capture.created_at)}
            <!-- Masquées plutôt que retirées : les vignettes ne sont pas recalculées. -->
            <li hidden={!shown.has(capture.name)} class:selected={selected?.name === capture.name} draggable="true"
              ondragstart={(e) => {
                e.dataTransfer?.clearData();
                e.dataTransfer?.setData(CAPTURE, capture.name);
              }}>
              <div class="card">
                <button class="preview" aria-label="Capture du {when} (double-clic pour ouvrir)" aria-pressed={selected?.name === capture.name}
                  onclick={() => (chosen = capture.name)}
                  ondblclick={() => run("open_capture", capture.name)}
                  onkeydown={(e) => {
                    if (e.key !== "Enter") return;
                    e.preventDefault();
                    void run("open_capture", capture.name);
                  }}>
                  <!-- Recalculée quand les dimensions changent, après un recadrage. -->
                  {#key `${capture.width}x${capture.height}`}
                    <Thumbnail name={capture.name} />
                  {/key}
                </button>
                <button class="star" class:on={capture.favorite} aria-pressed={capture.favorite} aria-label="Favori" title="Favori" onclick={() => describe(capture.name, { favorite: !capture.favorite })}><Icon name="star" size={17} filled={capture.favorite} /></button>
                <div class="tools" class:shown={exporting === capture.name}>
                  <button class="primary" disabled={busy} onclick={() => output(capture, "clipboard")}><Icon name="copy" size={15} />Copier</button>
                  <div class="menu up">
                    <button class="outline" disabled={busy} aria-label="Exporter" title="Exporter dans Téléchargements" aria-haspopup="menu" aria-expanded={exporting === capture.name} onclick={() => (exporting = exporting === capture.name ? "" : capture.name)}><Icon name="import" size={15} /><span class="word">Exporter</span></button>
                    {#if exporting === capture.name}
                      <div class="items formats" role="menu">
                        {#each FORMATS as format (format.id)}
                          <button role="menuitem" onclick={() => { exporting = ""; void output(capture, format.id); }}>{format.label}</button>
                        {/each}
                      </div>
                    {/if}
                  </div>
                  <span class="space"></span>
                  <button class="icon" aria-label="Ouvrir" title="Ouvrir" onclick={() => run("open_capture", capture.name)}><Icon name="open" size={17} /></button>
                  <button class="icon" aria-label="Afficher dans le Finder" title="Afficher dans le Finder" onclick={() => run("reveal_capture", capture.name)}><Icon name="folder" size={17} /></button>
                  <button class="icon danger" aria-label="Corbeille" title="Mettre à la corbeille" onclick={() => run("trash_capture", capture.name)}><Icon name="trash" size={17} /></button>
                </div>
              </div>
              <div class="caption">
                <strong title="{capture.title ?? ''} {when}">{capture.title ?? when}</strong>
                <div>
                  <span title={origin(capture)}>{origin(capture)}</span>
                  <label class="folder">
                    <Icon name="folder" size={13} />
                    <select aria-label="Dossier de la capture" value={capture.folder ?? ""} onchange={(e) => move(capture.name, e.currentTarget.value)}>
                      <option value="">Sans dossier</option>
                      {#each sortFolders(folders) as folder (folder)}
                        <option value={folder}>{folder.replaceAll("/", " › ")}</option>
                      {/each}
                    </select>
                    <Icon name="down" size={12} />
                  </label>
                </div>
              </div>
            </li>
          {/each}
        </ul>
      {/if}
    </div>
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

  {#if details}
    {#snippet detailsHeader()}
      <div class="panel-head">
        <strong>Détails</strong>
        <button class="toggle" aria-label="Fermer le panneau" title="Fermer" onclick={toggleDetails}><Icon name="close" size={17} /></button>
      </div>
    {/snippet}
    {#if selected}
      {#key selected.name}
        <Details capture={selected} {folders} known={tags} {busy} save={describe} {move} {output}
          open={(name) => run("open_capture", name)} reveal={(name) => run("reveal_capture", name)} trash={(name) => run("trash_capture", name)}
          close={toggleDetails} header={detailsHeader} />
      {/key}
    {:else}
      <aside class="nothing">
        {@render detailsHeader()}
        <p>Aucune capture à détailler.</p>
      </aside>
    {/if}
  {/if}
</div>

<style>
  :global(:root) {
    font: 13px -apple-system, BlinkMacSystemFont, "SF Pro Text", Inter, system-ui, sans-serif;
    -webkit-font-smoothing: antialiased;
  }
  :global(body) {
    margin: 0;
    overflow: hidden;
    background: var(--bg);
    color: var(--text);
    user-select: none;
    -webkit-user-select: none;
  }
  .layout {
    display: flex;
    height: 100vh;
  }
  button {
    border: 0;
    background: transparent;
    color: inherit;
    font: inherit;
    cursor: pointer;
  }
  button:disabled {
    opacity: 0.5;
    cursor: default;
  }
  button:focus-visible {
    outline: 2px solid #0a6cd6;
    outline-offset: 2px;
  }
  .primary,
  .outline,
  .chip,
  .import,
  .more,
  .toggle,
  .icon {
    display: flex;
    align-items: center;
    justify-content: center;
  }
  .primary {
    background: #0a6cd6;
    color: #fff;
    font-weight: 600;
  }
  .menu {
    position: relative;
  }
  .new {
    margin-bottom: 12px;
  }
  .new > .primary {
    gap: 9px;
    width: 100%;
    height: 42px;
    padding: 0 14px;
    border-radius: 11px;
    font-size: 15px;
  }
  .new > .primary span {
    flex: 1;
    text-align: left;
  }
  .new.rail > .primary {
    width: 44px;
    height: 44px;
    padding: 0;
    border-radius: 12px;
  }
  .foot {
    display: flex;
    gap: 6px;
    padding-top: 8px;
  }
  .foot.rail {
    flex-direction: column;
    align-items: center;
  }
  .import,
  .more {
    height: 32px;
    border: 1px solid rgb(var(--ink) / 14%);
    border-radius: 9px;
    background: var(--field);
    font-size: 13px;
    font-weight: 600;
    white-space: nowrap;
  }
  .import {
    flex: 1;
    gap: 6px;
  }
  .more {
    width: 32px;
    color: var(--soft);
  }
  .rail .import,
  .rail .more {
    flex: none;
    width: 44px;
    height: 44px;
    border: 0;
    border-radius: 12px;
    background: transparent;
  }
  .items {
    position: absolute;
    z-index: 10;
    top: calc(100% + 4px);
    left: 0;
    display: flex;
    flex-direction: column;
    min-width: 230px;
    padding: 5px;
    border: 1px solid rgb(var(--ink) / 12%);
    border-radius: 11px;
    background: var(--popup);
    box-shadow: 0 12px 32px rgb(20 30 50 / 22%);
  }
  .up .items {
    top: auto;
    bottom: calc(100% + 6px);
  }
  .foot .items {
    right: 0;
    left: auto;
  }
  .foot.rail .items {
    right: auto;
    left: 0;
  }
  .items button {
    display: flex;
    justify-content: space-between;
    gap: 16px;
    padding: 7px 10px;
    border-radius: 7px;
    text-align: left;
    white-space: nowrap;
  }
  .items button:hover {
    background: #0a6cd6;
    color: #fff;
  }
  .items .hint {
    opacity: 0.6;
  }
  .items.formats {
    min-width: 100px;
  }
  .items hr {
    width: 100%;
    margin: 4px 0;
    border: 0;
    border-top: 1px solid rgb(var(--ink) / 10%);
  }
  .about {
    gap: 2px;
    min-width: 290px;
    padding: 12px 14px;
  }
  .about .release {
    color: var(--muted);
  }
  .about dl {
    display: grid;
    grid-template-columns: auto 1fr;
    gap: 6px 12px;
    margin: 0;
  }
  .about dt {
    color: var(--muted);
    font-variant-numeric: tabular-nums;
    white-space: nowrap;
  }
  .about dd {
    margin: 0;
  }
  main {
    position: relative;
    display: flex;
    flex: 1;
    flex-direction: column;
    gap: 18px;
    min-width: 0;
    padding-top: 12px;
  }
  header,
  .filters {
    display: flex;
    flex: none;
    align-items: center;
    padding: 0 26px;
  }
  header {
    gap: 12px;
  }
  h1 {
    margin: 0;
    overflow: hidden;
    font-size: 28px;
    font-weight: 700;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .count {
    color: var(--muted);
    font-size: 15px;
    white-space: nowrap;
  }
  .toggle {
    flex: none;
    width: 36px;
    height: 36px;
    border-radius: 10px;
    background: rgb(var(--ink) / 6%);
    color: var(--soft);
  }
  .toggle[aria-pressed="true"] {
    background: rgb(10 108 214 / 14%);
    color: var(--accent-text);
  }
  .end {
    margin-left: auto;
  }
  .filters {
    flex-wrap: wrap;
    gap: 10px;
  }
  .search,
  .filters select,
  .chip {
    box-sizing: border-box;
    height: 38px;
    border: 1px solid rgb(var(--ink) / 12%);
    border-radius: 10px;
    background-color: var(--field);
    color: var(--text);
    font: inherit;
    font-size: 14px;
    font-weight: 500;
  }
  .search {
    display: flex;
    flex: 1;
    align-items: center;
    gap: 10px;
    min-width: 220px;
    padding: 0 14px;
    color: var(--muted);
  }
  .search:focus-within {
    border-color: #0a6cd6;
  }
  .search input {
    flex: 1;
    min-width: 0;
    border: 0;
    outline: 0;
    background: transparent;
    font: inherit;
    font-weight: 400;
  }
  .filters select {
    max-width: 180px;
    padding: 0 30px 0 13px;
    appearance: none;
    -webkit-appearance: none;
    background-image: url("data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' width='14' height='14' viewBox='0 0 24 24' fill='none' stroke='%238a8a92' stroke-width='2' stroke-linecap='round'%3E%3Cpath d='M7 10l5 5 5-5'/%3E%3C/svg%3E");
    background-repeat: no-repeat;
    background-position: right 10px center;
  }
  .chip {
    gap: 7px;
    padding: 0 13px;
  }
  .chip[aria-pressed="true"] {
    border-color: #0a6cd6;
    background: rgb(10 108 214 / 14%);
    color: var(--accent-text);
  }
  .error {
    flex: none;
    margin: 0;
    padding: 0 26px;
    color: var(--danger);
  }
  .scroll {
    flex: 1;
    min-height: 0;
    padding: 2px 26px 24px;
    overflow-y: auto;
  }
  .empty {
    color: var(--muted);
    font-size: 14px;
  }
  ul {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(250px, 1fr));
    gap: 22px 20px;
    margin: 0;
    padding: 0;
    list-style: none;
  }
  li {
    display: flex;
    flex-direction: column;
    gap: 10px;
    min-width: 0;
  }
  li[hidden] {
    display: none;
  }
  .card {
    position: relative;
    padding: 10px;
    border: 1px solid rgb(var(--ink) / 7%);
    border-radius: 16px;
    background: var(--card);
    container-type: inline-size;
  }
  .selected .card {
    border-color: #0a6cd6;
    box-shadow: 0 0 0 1px #0a6cd6;
  }
  .preview {
    display: block;
    width: 100%;
    height: 190px;
    padding: 0;
    overflow: hidden;
    border-radius: 8px;
    background: var(--field);
  }
  .star {
    position: absolute;
    top: 20px;
    left: 20px;
    display: flex;
    align-items: center;
    justify-content: center;
    width: 30px;
    height: 30px;
    padding: 0;
    border-radius: 50%;
    background: var(--glass);
    box-shadow: 0 1px 4px rgb(0 0 0 / 15%);
    color: var(--muted);
  }
  .star.on {
    color: #d99a00;
  }
  /* Invisibles mais présentes : le clavier les atteint, et elles apparaissent alors. */
  .tools {
    position: absolute;
    right: 10px;
    bottom: 10px;
    left: 10px;
    display: flex;
    align-items: center;
    gap: 4px;
    padding: 7px;
    border-radius: 12px;
    background: var(--glass);
    box-shadow: 0 6px 20px rgb(20 30 50 / 25%);
    opacity: 0;
    pointer-events: none;
  }
  li:hover .tools,
  li:focus-within .tools,
  .selected .tools,
  .tools.shown {
    opacity: 1;
    pointer-events: auto;
  }
  .tools .primary,
  .outline {
    gap: 6px;
    height: 32px;
    padding: 0 10px;
    border-radius: 9px;
    font-size: 13px;
    font-weight: 600;
  }
  .outline {
    border: 1px solid rgb(var(--ink) / 14%);
    background: var(--field);
  }
  .icon {
    width: 28px;
    height: 32px;
    padding: 0;
    border-radius: 8px;
    color: var(--soft);
  }
  .icon:hover {
    background: rgb(var(--ink) / 6%);
  }
  .icon.danger {
    color: var(--danger);
  }
  .space {
    flex: 1;
  }
  @container (max-width: 310px) {
    .word {
      display: none;
    }
  }
  .caption {
    display: flex;
    flex-direction: column;
    gap: 3px;
    padding: 0 4px;
  }
  .caption strong {
    overflow: hidden;
    font-size: 16px;
    font-weight: 600;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .caption > div {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    color: var(--muted);
  }
  .caption span {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .folder {
    display: flex;
    flex: none;
    align-items: center;
    gap: 6px;
    max-width: 55%;
    height: 24px;
    padding: 0 8px;
    border-radius: 7px;
    background: rgb(var(--ink) / 6%);
    color: var(--soft);
    font-size: 12px;
    font-weight: 500;
  }
  .folder select {
    min-width: 0;
    padding: 0;
    border: 0;
    background: transparent;
    color: inherit;
    font: inherit;
    text-overflow: ellipsis;
    appearance: none;
    -webkit-appearance: none;
    field-sizing: content;
  }
  .panel-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    font-size: 15px;
  }
  .panel-head .toggle {
    width: 30px;
    height: 30px;
    background: transparent;
    color: var(--muted);
  }
  .nothing {
    flex: none;
    box-sizing: border-box;
    width: 300px;
    padding: 12px 20px;
    border-left: 1px solid rgb(var(--ink) / 8%);
    background: var(--panel);
    color: var(--muted);
  }
  .dropzone {
    position: absolute;
    inset: 8px;
    display: flex;
    align-items: center;
    justify-content: center;
    border: 3px dashed #0a6cd6;
    border-radius: 14px;
    background: rgb(10 108 214 / 16%);
    font-size: 18px;
    font-weight: 600;
    pointer-events: none;
  }
  .notice {
    position: absolute;
    bottom: 16px;
    left: 50%;
    display: flex;
    align-items: center;
    gap: 12px;
    max-width: calc(100% - 32px);
    padding: 9px 14px;
    border-radius: 10px;
    background: #1c1c1e;
    color: #fff;
    box-shadow: 0 4px 16px rgb(0 0 0 / 30%);
    transform: translateX(-50%);
    white-space: nowrap;
  }
  .notice button {
    color: #8ec2ff;
  }
</style>
