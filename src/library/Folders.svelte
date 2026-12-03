<script lang="ts">
  import { folderName, folderParent, joinFolder, sortFolders, within, type Capture } from "./filter";

  interface Props {
    folders: string[];
    captures: Capture[];
    selected: string | null;
    select: (folder: string | null) => void;
    create: (path: string) => void;
    rename: (from: string, to: string) => void;
    remove: (path: string) => void;
    /** Capture déposée sur un dossier ; "" : hors de tout dossier. */
    drop: (name: string, folder: string) => void;
  }
  let { folders, captures, selected, select, create, rename, remove, drop }: Props = $props();

  const CAPTURE = "application/x-snapscreen-capture";
  const FOLDER = "application/x-snapscreen-folder";

  let input = $state<{ kind: "new" | "rename"; parent: string; value: string } | null>(null);
  let over = $state<string | null>(null);
  let confirming = $state(false);

  const tree = $derived(sortFolders(folders));
  const count = (folder: string) => captures.filter((c) => within(c.folder, folder)).length;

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

<nav aria-label="Dossiers">
  <button class="row" class:active={selected === null} onclick={() => select(null)}>
    <span>Toutes les captures</span><small>{captures.length}</small>
  </button>
  <button class="row" class:active={selected === ""} class:over={over === ""} use:target={""} onclick={() => select("")}>
    <span>Sans dossier</span><small>{count("")}</small>
  </button>

  <h2>Dossiers</h2>
  {#each tree as folder (folder)}
    {@const depth = folder.split("/").length - 1}
    {#if input?.kind === "rename" && selected === folder}
      <div style="padding-left:{depth * 14}px">{@render field()}</div>
    {:else}
      <button class="row" class:active={selected === folder} class:over={over === folder} style="padding-left:{8 + depth * 14}px" title={folder} draggable="true" use:target={folder}
        ondragstart={(e) => e.dataTransfer?.setData(FOLDER, folder)}
        onclick={() => select(folder)}>
        <span>📁 {folderName(folder)}</span><small>{count(folder)}</small>
      </button>
    {/if}
    {#if input?.kind === "new" && input.parent === folder}
      <div style="padding-left:{(depth + 1) * 14}px">{@render field()}</div>
    {/if}
  {/each}
  {#if input?.kind === "new" && !input.parent}
    {@render field()}
  {/if}

  <div class="actions">
    <button onclick={() => (input = { kind: "new", parent: "", value: "" })}>+ Dossier</button>
    {#if selected}
      {@const current = selected}
      <button onclick={() => (input = { kind: "new", parent: current, value: "" })}>+ Sous-dossier</button>
      <button onclick={() => (input = { kind: "rename", parent: folderParent(current), value: folderName(current) })}>Renommer</button>
      {#if confirming}
        <button class="danger" onclick={() => remove(current)}>Confirmer la suppression</button>
        <p>Les captures et sous-dossiers remontent d'un niveau.</p>
      {:else}
        <button onclick={() => (confirming = true)}>Supprimer le dossier</button>
      {/if}
    {/if}
  </div>

  <!-- Déposer un dossier ici le ramène au premier niveau. -->
  <div class="root" class:over={over === ""} use:target={""}></div>
</nav>

<style>
  nav {
    display: flex;
    flex-direction: column;
    gap: 2px;
    box-sizing: border-box;
    width: 210px;
    height: 100vh;
    padding: 16px 8px;
    overflow-y: auto;
    border-right: 1px solid color-mix(in srgb, CanvasText 12%, transparent);
    background: color-mix(in srgb, CanvasText 3%, Canvas);
  }
  h2 {
    margin: 14px 8px 4px;
    font-size: 11px;
    letter-spacing: 0.06em;
    text-transform: uppercase;
    opacity: 0.6;
  }
  .row {
    display: flex;
    flex: none;
    justify-content: space-between;
    gap: 8px;
    padding: 5px 8px;
    border: 0;
    border-radius: 6px;
    background: transparent;
    color: inherit;
    font: inherit;
    text-align: left;
    cursor: pointer;
  }
  .row span {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .row:hover {
    background: color-mix(in srgb, CanvasText 8%, transparent);
  }
  .row.active {
    background: #0070d6;
    color: #fff;
  }
  .over {
    outline: 2px solid #0090ff;
    outline-offset: -2px;
  }
  small {
    opacity: 0.6;
  }
  input {
    box-sizing: border-box;
    width: 100%;
    padding: 4px 8px;
    font: inherit;
  }
  .actions {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: 6px;
    margin-top: 10px;
    padding: 0 4px;
  }
  .actions p {
    margin: 0;
    font-size: 11px;
    opacity: 0.6;
  }
  .danger {
    color: #e5484d;
  }
  .root {
    flex: 1;
    min-height: 24px;
    border-radius: 6px;
  }
</style>
