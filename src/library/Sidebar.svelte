<script lang="ts">
  import type { Snippet } from "svelte";
  import { VIEWS, folderName, folderParent, joinFolder, sortFolders, within, matches, noFilters, type Capture, type View } from "./filter";
  import Icon, { type IconName } from "./Icon.svelte";

  interface Props {
    open: boolean;
    expand: () => void;
    folders: string[];
    captures: Capture[];
    now: number;
    view: View;
    selected: string | null;
    app: string;
    show: (view: View) => void;
    select: (folder: string) => void;
    pickApp: (app: string) => void;
    create: (path: string) => void;
    rename: (from: string, to: string) => void;
    remove: (path: string) => void;
    /** Capture déposée sur un dossier ; "" : hors de tout dossier. */
    drop: (name: string, folder: string) => void;
    newCapture: Snippet;
    footer: Snippet;
  }
  let { open, expand, folders, captures, now, view, selected, app, show, select, pickApp, create, rename, remove, drop, newCapture, footer }: Props = $props();

  const CAPTURE = "application/x-snapscreen-capture";
  const FOLDER = "application/x-snapscreen-folder";
  const ICONS: Record<View, IconName> = { all: "grid", favorites: "star", annotated: "pencil", recent: "clock" };
  const TINTS = ["#3b82f6", "#f08a3c", "#0a6cd6", "#30a46c", "#8e4ec6", "#e93d82", "#d99a00", "#12a594"];

  let input = $state<{ kind: "new" | "rename"; parent: string; value: string } | null>(null);
  let over = $state<string | null>(null);
  let confirming = $state(false);

  const tree = $derived(sortFolders(folders));
  const count = (folder: string) => captures.filter((c) => within(c.folder, folder)).length;
  const viewCount = (v: View) => captures.filter((c) => matches(c, { ...noFilters(), view: v }, now)).length;
  /** Les applications les plus capturées d'abord. */
  const apps = $derived.by(() => {
    const found = new Map<string, number>();
    for (const c of captures) if (c.app) found.set(c.app, (found.get(c.app) ?? 0) + 1);
    return [...found].sort((a, b) => b[1] - a[1] || a[0].localeCompare(b[0], "fr"));
  });
  const tint = (name: string) => TINTS[[...name].reduce((sum, c) => sum + c.charCodeAt(0), 0) % TINTS.length];
  const current = $derived(view === "all" ? selected : null);

  $effect(() => {
    void selected;
    confirming = false;
  });

  function submit() {
    if (!input) return;
    const { kind, parent, value } = input;
    input = null;
    const name = value.trim().replaceAll("/", "-");
    if (!name) return;
    if (kind === "new") create(joinFolder(parent, name));
    else if (selected) rename(selected, joinFolder(parent, name));
  }

  /** Accepte captures et dossiers ; `target` "" désigne la racine. */
  function target(node: HTMLElement, folder: string) {
    const accepts = (e: DragEvent) => e.dataTransfer?.types.some((t) => t === CAPTURE || t === FOLDER);
    const enter = (e: DragEvent) => {
      if (!accepts(e)) return;
      e.preventDefault();
      over = folder;
    };
    const leave = () => over === folder && (over = null);
    const dropped = (e: DragEvent) => {
      if (!accepts(e)) return;
      e.preventDefault();
      e.stopPropagation();
      over = null;
      const capture = e.dataTransfer!.getData(CAPTURE);
      if (capture) return drop(capture, folder);
      const moved = e.dataTransfer!.getData(FOLDER);
      if (moved && folder !== moved && folderParent(moved) !== folder) rename(moved, joinFolder(folder, folderName(moved)));
    };
    node.addEventListener("dragover", enter);
    node.addEventListener("dragleave", leave);
    node.addEventListener("drop", dropped);
    return {
      destroy() {
        node.removeEventListener("dragover", enter);
        node.removeEventListener("dragleave", leave);
        node.removeEventListener("drop", dropped);
      },
    };
  }

  /** La valeur liée est posée après le montage : on sélectionne ensuite. */
  const focus = (node: HTMLInputElement) =>
    queueMicrotask(() => {
      node.focus();
      node.select();
    });
</script>

{#snippet logo()}
  <svg width="40" height="40" viewBox="0 0 32 32" role="img" aria-label="SnapScreen">
    <defs><linearGradient id="brand" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#3b97ff" /><stop offset="1" stop-color="#0a56c8" /></linearGradient></defs>
    <rect width="32" height="32" rx="9" fill="url(#brand)" />
    <path d="M9 13V11a2 2 0 0 1 2-2h2M19 9h2a2 2 0 0 1 2 2v2M23 19v2a2 2 0 0 1-2 2h-2M13 23h-2a2 2 0 0 1-2-2v-2" fill="none" stroke="#fff" stroke-width="2" stroke-linecap="round" />
    <circle cx="16" cy="16" r="2.6" fill="#fff" />
  </svg>
{/snippet}

{#snippet field()}
  {#if input}
    <input use:focus bind:value={input.value} aria-label="Nom du dossier" placeholder="Nom du dossier" maxlength="60"
      onblur={submit}
      onkeydown={(e) => {
        if (e.key === "Enter") submit();
        else if (e.key === "Escape") input = null;
      }} />
  {/if}
{/snippet}

<nav class:rail={!open} aria-label="Bibliothèque">
  <div class="brand">
    {@render logo()}
    {#if open}<span>Snap<em>Screen</em></span>{/if}
  </div>
  {@render newCapture()}

  <div class="places">
    {#each VIEWS as v (v.id)}
      {@const active = view === v.id && (v.id !== "all" || (selected === null && !app))}
      <button class="row" class:active aria-pressed={active} aria-label={open ? undefined : v.label} title={open ? undefined : v.label} onclick={() => show(v.id)}>
        <Icon name={ICONS[v.id]} size={open ? 18 : 22} />
        {#if open}<span>{v.label}</span><small>{v.id === "recent" ? "" : viewCount(v.id)}</small>{/if}
      </button>
    {/each}

    {#if !open}
      <button class="row" aria-label="Dossiers" title="Dossiers" onclick={expand}><Icon name="folder" size={22} /></button>
      <button class="row" aria-label="Applications" title="Applications" onclick={expand}><Icon name="screen" size={22} /></button>
    {:else}
      <h2>Dossiers</h2>
      <button class="row" class:active={current === ""} class:over={over === ""} use:target={""} onclick={() => select("")}>
        <Icon name="folder" /><span>Sans dossier</span><small>{count("")}</small>
      </button>
      {#each tree as folder (folder)}
        {@const depth = folder.split("/").length - 1}
        {#if input?.kind === "rename" && selected === folder}
          <div style="padding-left:{depth * 16}px">{@render field()}</div>
        {:else}
          <button class="row" class:active={current === folder} class:over={over === folder} style="padding-left:{10 + depth * 16}px" title={folder} draggable="true" use:target={folder}
            ondragstart={(e) => e.dataTransfer?.setData(FOLDER, folder)}
            onclick={() => select(folder)}>
            <Icon name="folder" /><span>{folderName(folder)}</span><small>{count(folder)}</small>
          </button>
        {/if}
        {#if input?.kind === "new" && input.parent === folder}
          <div style="padding-left:{(depth + 1) * 16}px">{@render field()}</div>
        {/if}
      {/each}
      {#if input?.kind === "new" && !input.parent}
        {@render field()}
      {/if}
      <button class="add" onclick={() => (input = { kind: "new", parent: "", value: "" })}><Icon name="plus" size={15} />Dossier</button>
      {#if current}
        {@const folder = current}
        <div class="manage">
          <button onclick={() => (input = { kind: "new", parent: folder, value: "" })}>+ Sous-dossier</button>
          <button onclick={() => (input = { kind: "rename", parent: folderParent(folder), value: folderName(folder) })}>Renommer</button>
          {#if confirming}
            <button class="danger" onclick={() => remove(folder)}>Confirmer la suppression</button>
            <p>Les captures et sous-dossiers remontent d'un niveau.</p>
          {:else}
            <button onclick={() => (confirming = true)}>Supprimer</button>
          {/if}
        </div>
      {/if}

      {#if apps.length}
        <h2>Applications</h2>
        {#each apps as [name, total] (name)}
          <button class="row app" class:active={app === name} aria-pressed={app === name} onclick={() => pickApp(name)}>
            <i style:background={tint(name)}></i><span>{name}</span><small>{total}</small>
          </button>
        {/each}
      {/if}
    {/if}
    <!-- Déposer un dossier ici le ramène au premier niveau. -->
    <div class="root" class:over={over === ""} use:target={""}></div>
  </div>

  {@render footer()}
</nav>

<style>
  nav {
    display: flex;
    flex: none;
    flex-direction: column;
    box-sizing: border-box;
    width: 260px;
    min-height: 0;
    padding: 12px 14px 16px;
    border-right: 1px solid rgb(var(--ink) / 8%);
    background: var(--panel);
  }
  .rail {
    align-items: center;
    width: 68px;
    padding: 12px 0 14px;
  }
  .brand {
    display: flex;
    align-items: center;
    gap: 11px;
    padding: 0 8px 18px;
    font-size: 22px;
    font-weight: 700;
    letter-spacing: -0.01em;
  }
  .rail .brand {
    padding: 0 0 12px;
  }
  em {
    color: var(--accent-text);
    font-style: normal;
  }
  .places {
    display: flex;
    flex: 1;
    flex-direction: column;
    gap: 3px;
    min-height: 0;
    margin: 0 -4px;
    padding: 0 4px;
    overflow-y: auto;
  }
  .rail .places {
    align-items: center;
    gap: 6px;
    width: 100%;
    margin: 0;
    padding: 0;
  }
  h2 {
    margin: 0;
    padding: 18px 10px 6px;
    color: var(--muted);
    font-size: 11px;
    font-weight: 700;
    letter-spacing: 0.07em;
    text-transform: uppercase;
  }
  button {
    border: 0;
    background: transparent;
    color: inherit;
    font: inherit;
    cursor: pointer;
  }
  .row {
    display: flex;
    flex: none;
    align-items: center;
    gap: 10px;
    height: 36px;
    padding: 0 10px;
    border-radius: 9px;
    font-size: 15px;
    font-weight: 500;
    text-align: left;
  }
  .rail .row {
    justify-content: center;
    width: 44px;
    height: 44px;
    padding: 0;
    border-radius: 12px;
  }
  .row span {
    flex: 1;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .row small {
    color: var(--muted);
    font-size: 13px;
    font-weight: 400;
  }
  .app {
    height: 32px;
    font-size: 14px;
    font-weight: 400;
  }
  i {
    flex: none;
    width: 10px;
    height: 10px;
    margin: 0 4px;
    border-radius: 3px;
  }
  .row:hover {
    background: rgb(var(--ink) / 5%);
  }
  .row.active {
    background: #0a6cd6;
    color: #fff;
    font-weight: 600;
  }
  .row.active small {
    color: #d7e8ff;
  }
  .row.active i {
    box-shadow: 0 0 0 1px #fff;
  }
  .over {
    outline: 2px solid #0090ff;
    outline-offset: -2px;
  }
  .add {
    display: flex;
    flex: none;
    align-items: center;
    justify-content: center;
    gap: 8px;
    height: 34px;
    margin-top: 4px;
    border: 1px dashed rgb(var(--ink) / 25%);
    border-radius: 9px;
    color: var(--muted);
    font-size: 14px;
    font-weight: 500;
  }
  .manage {
    display: flex;
    flex-wrap: wrap;
    gap: 2px 4px;
    padding-top: 4px;
  }
  .manage button {
    padding: 3px 8px;
    border-radius: 6px;
    color: var(--accent-text);
    font-size: 12px;
    font-weight: 500;
  }
  .manage .danger {
    color: var(--danger);
  }
  .manage p {
    margin: 0;
    padding: 0 8px;
    color: var(--muted);
    font-size: 11px;
  }
  input {
    box-sizing: border-box;
    width: 100%;
    height: 34px;
    padding: 0 10px;
    border: 1px solid #0a6cd6;
    border-radius: 9px;
    font: inherit;
  }
  .root {
    flex: 1;
    align-self: stretch;
    min-height: 16px;
    border-radius: 8px;
  }
</style>
