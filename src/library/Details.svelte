<script lang="ts">
  import { onMount, type Snippet } from "svelte";
  import { KINDS, addTags, sortFolders, type Capture, type Edits } from "./filter";
  import { FORMATS, type Format } from "../editor/output";
  import Icon from "./Icon.svelte";
  import Thumbnail from "./Thumbnail.svelte";

  interface Props {
    capture: Capture;
    folders: string[];
    known: string[];
    busy: boolean;
    save: (name: string, change: Partial<Edits>) => void;
    move: (name: string, folder: string) => void;
    output: (capture: Capture, format: Format | "clipboard") => void;
    open: (name: string) => void;
    reveal: (name: string) => void;
    trash: (name: string) => void;
    close: () => void;
    header: Snippet;
  }
  let { capture, folders, known, busy, save, move, output, open, reveal, trash, close, header }: Props = $props();

  // Le panneau est recréé pour chaque capture : la saisie part de son état et un
  // rafraîchissement ne l'écrase pas.
  // svelte-ignore state_referenced_locally
  const { name } = capture;
  // svelte-ignore state_referenced_locally
  let title = $state(capture.title ?? "");
  // svelte-ignore state_referenced_locally
  let description = $state(capture.description ?? "");
  let tag = $state("");
  // svelte-ignore state_referenced_locally
  let saved = { title, description };

  const date = new Intl.DateTimeFormat("fr", { dateStyle: "medium", timeStyle: "short" });
  const suggestions = $derived(known.filter((k) => !capture.tags.some((t) => t.toLowerCase() === k.toLowerCase())));

  function commit() {
    const change: Partial<Edits> = {};
    if (title !== saved.title) change.title = title;
    if (description !== saved.description) change.description = description;
    if (!Object.keys(change).length) return;
    saved = { title, description };
    save(name, change);
  }

  function add() {
    if (!tag.trim()) return;
    save(name, { tags: addTags(capture.tags, tag) });
    tag = "";
  }

  // Changer de capture pendant la saisie ne la perd pas.
  onMount(() => commit);
</script>

<aside aria-label="Détails">
  {@render header()}
  <button class="preview" aria-label="Ouvrir la capture" onclick={() => open(name)}>
    {#key `${capture.width}x${capture.height}`}
      <Thumbnail {name} />
    {/key}
  </button>

  <div class="name">
    <input bind:value={title} aria-label="Nom de la capture" placeholder="Ajouter un nom" maxlength="200" onblur={commit} onkeydown={(e) => e.key === "Enter" && e.currentTarget.blur()} />
    <button class="star" class:on={capture.favorite} aria-label="Favori" aria-pressed={capture.favorite} title="Favori" onclick={() => save(name, { favorite: !capture.favorite })}><Icon name="star" size={20} filled={capture.favorite} /></button>
  </div>

  <dl>
    <div><dt>Date</dt><dd>{date.format(capture.created_at)}</dd></div>
    <div><dt>Source</dt><dd>{capture.kind ? KINDS[capture.kind] : "—"}</dd></div>
    <div><dt>Dimensions</dt><dd>{capture.width} × {capture.height}</dd></div>
    <div><dt>Application</dt><dd>{capture.app ?? "—"}</dd></div>
  </dl>

  <label>
    Dossier
    <select value={capture.folder ?? ""} onchange={(e) => move(name, e.currentTarget.value)}>
      <option value="">Sans dossier</option>
      {#each sortFolders(folders) as folder (folder)}
        <option value={folder}>{folder.replaceAll("/", " › ")}</option>
      {/each}
    </select>
  </label>

  <label>
    Description
    <textarea bind:value={description} rows="3" maxlength="4000" onblur={commit}></textarea>
  </label>

  <label>
    Étiquettes
    <input bind:value={tag} list="known-tags" maxlength="200" placeholder="Tapez puis Entrée" onblur={add}
      oninput={() => tag.includes(",") && add()}
      onkeydown={(e) => e.key === "Enter" && !e.isComposing && add()} />
  </label>
  <datalist id="known-tags">
    {#each suggestions as known (known)}
      <option value={known}></option>
    {/each}
  </datalist>
  {#if capture.tags.length}
    <ul>
      {#each capture.tags as t (t)}
        <li>{t}<button aria-label="Retirer l'étiquette {t}" onclick={() => save(name, { tags: capture.tags.filter((o) => o !== t) })}><Icon name="close" size={12} /></button></li>
      {/each}
    </ul>
  {/if}

  <span class="space"></span>
  <button class="copy" disabled={busy} onclick={() => output(capture, "clipboard")}><Icon name="copy" size={17} />Copier</button>
  <div class="group">
    {#each FORMATS as format (format.id)}
      <button class="strong" disabled={busy} title="Enregistrer en {format.label} dans Téléchargements" onclick={() => output(capture, format.id)}><Icon name="import" size={15} />{format.label}</button>
    {/each}
  </div>
  <div class="group">
    <button onclick={() => open(name)}><Icon name="open" size={15} />Ouvrir</button>
    <button onclick={() => reveal(name)}><Icon name="folder" size={15} />Finder</button>
    <button class="danger" onclick={() => trash(name)}><Icon name="trash" size={15} />Corbeille</button>
  </div>
</aside>

<style>
  aside {
    display: flex;
    flex: none;
    flex-direction: column;
    gap: 14px;
    box-sizing: border-box;
    width: 300px;
    padding: 12px 20px 20px;
    overflow-y: auto;
    border-left: 1px solid rgb(var(--ink) / 8%);
    background: var(--panel);
  }
  aside > * {
    flex: none;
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
  .preview {
    height: 156px;
    padding: 8px;
    border: 1px solid rgb(var(--ink) / 8%);
    border-radius: 12px;
    background: var(--field);
    overflow: hidden;
  }
  .name {
    display: flex;
    align-items: center;
    gap: 8px;
  }
  .name input {
    flex: 1;
    min-width: 0;
    padding: 4px 6px;
    margin-left: -6px;
    border: 1px solid transparent;
    border-radius: 7px;
    background: transparent;
    font-size: 17px;
    font-weight: 600;
  }
  .name input:hover,
  .name input:focus {
    border-color: rgb(var(--ink) / 14%);
    background: var(--field);
  }
  .star {
    display: flex;
    padding: 4px;
    color: var(--muted);
  }
  .star.on {
    color: #d99a00;
  }
  dl {
    margin: 0;
  }
  dl div {
    display: flex;
    justify-content: space-between;
    gap: 12px;
    padding: 8px 0;
    border-bottom: 1px solid rgb(var(--ink) / 8%);
    font-size: 13px;
  }
  dt {
    color: var(--muted);
  }
  dd {
    margin: 0;
    font-weight: 500;
    text-align: right;
  }
  label {
    display: flex;
    flex-direction: column;
    gap: 6px;
    color: var(--muted);
    font-size: 12px;
  }
  select,
  textarea,
  label input {
    box-sizing: border-box;
    width: 100%;
    padding: 0 10px;
    border: 1px solid rgb(var(--ink) / 14%);
    border-radius: 9px;
    background: var(--field);
    color: var(--text);
    font: inherit;
    font-size: 14px;
  }
  select,
  label input {
    height: 36px;
  }
  select {
    appearance: none;
    -webkit-appearance: none;
    padding-right: 30px;
    background: var(--field) url("data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' width='14' height='14' viewBox='0 0 24 24' fill='none' stroke='%238a8a92' stroke-width='2' stroke-linecap='round'%3E%3Cpath d='M7 10l5 5 5-5'/%3E%3C/svg%3E") no-repeat right 10px center;
  }
  textarea {
    padding-block: 8px;
    resize: vertical;
  }
  ul {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
    margin: -6px 0 0;
    padding: 0;
    list-style: none;
  }
  li {
    display: flex;
    align-items: center;
    gap: 3px;
    padding: 3px 4px 3px 10px;
    border-radius: 99px;
    background: rgb(10 108 214 / 14%);
    font-size: 12px;
  }
  li button {
    display: flex;
    padding: 2px;
  }
  .space {
    flex: 1;
  }
  .copy,
  .group button {
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 7px;
    border-radius: 10px;
  }
  .copy {
    height: 40px;
    background: #0a6cd6;
    color: #fff;
    font-size: 14px;
    font-weight: 600;
  }
  .group {
    display: flex;
    gap: 6px;
    margin-top: -6px;
  }
  .group button {
    flex: 1;
    gap: 5px;
    height: 36px;
    border: 1px solid rgb(var(--ink) / 14%);
    border-radius: 9px;
    background: var(--field);
    font-size: 13px;
    font-weight: 500;
  }
  .group .strong {
    font-weight: 600;
  }
  .group .danger {
    color: var(--danger);
  }
</style>
