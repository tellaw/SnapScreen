<script lang="ts">
  import { onMount } from "svelte";
  import { addTags, type Capture } from "./filter";

  export type Edits = { title: string; description: string; tags: string[]; favorite: boolean };

  let { capture, known, save, close }: { capture: Capture; known: string[]; save: (edits: Edits) => Promise<void>; close: () => void } = $props();

  // La saisie part de l'état à l'ouverture : un rafraîchissement ne l'écrase pas.
  // svelte-ignore state_referenced_locally
  let title = $state(capture.title ?? "");
  // svelte-ignore state_referenced_locally
  let description = $state(capture.description ?? "");
  // svelte-ignore state_referenced_locally
  let tags = $state([...capture.tags]);
  let input = $state("");
  let error = $state("");
  let dialog: HTMLDialogElement;

  const suggestions = $derived(known.filter((k) => !tags.some((t) => t.toLowerCase() === k.toLowerCase())));

  function add() {
    tags = addTags(tags, input);
    input = "";
  }

  async function submit(e: SubmitEvent) {
    e.preventDefault();
    // Une étiquette tapée sans validation est conservée.
    add();
    try {
      await save({ title, description, tags: $state.snapshot(tags), favorite: capture.favorite });
      close();
    } catch (reason) {
      error = String(reason);
    }
  }

  onMount(() => dialog.showModal());
</script>

<dialog bind:this={dialog} onclose={close} aria-label="Détails de la capture">
  <form onsubmit={submit}>
    <label>
      Nom
      <input bind:value={title} maxlength="200" />
    </label>
    <label>
      Description
      <textarea bind:value={description} rows="4" maxlength="4000"></textarea>
    </label>
    <label>
      Étiquettes
      <input bind:value={input} list="known-tags" maxlength="200" placeholder="Tapez puis Entrée, ou séparez par des virgules"
        oninput={() => input.includes(",") && add()}
        onkeydown={(e) => {
          if (e.key === "Enter" && !e.isComposing && input.trim()) {
            e.preventDefault();
            add();
          }
        }} />
    </label>
    <datalist id="known-tags">
      {#each suggestions as tag (tag)}
        <option value={tag}></option>
      {/each}
    </datalist>
    {#if tags.length}
      <ul>
        {#each tags as tag (tag)}
          <li>{tag}<button type="button" aria-label="Retirer l'étiquette {tag}" onclick={() => (tags = tags.filter((t) => t !== tag))}>✕</button></li>
        {/each}
      </ul>
    {/if}
    {#if error}<p role="alert">{error}</p>{/if}
    <div class="actions">
      <button type="button" onclick={close}>Annuler</button>
      <button type="submit" class="primary">Enregistrer</button>
    </div>
  </form>
</dialog>

<style>
  dialog {
    width: min(460px, calc(100vw - 48px));
    padding: 16px;
    border: 1px solid color-mix(in srgb, CanvasText 20%, transparent);
    border-radius: 12px;
    background: Canvas;
    color: CanvasText;
  }
  dialog::backdrop {
    background: rgb(0 0 0 / 40%);
  }
  form,
  label {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }
  form {
    gap: 12px;
  }
  input,
  textarea {
    padding: 5px 8px;
    font: inherit;
  }
  textarea {
    resize: vertical;
  }
  ul {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
    margin: 0;
    padding: 0;
    list-style: none;
  }
  li {
    display: flex;
    align-items: center;
    gap: 2px;
    padding: 2px 4px 2px 10px;
    border-radius: 99px;
    background: color-mix(in srgb, #0090ff 20%, transparent);
  }
  li button {
    border: 0;
    background: transparent;
    color: inherit;
    cursor: pointer;
  }
  p {
    margin: 0;
    color: #e5484d;
  }
  .actions {
    display: flex;
    justify-content: flex-end;
    gap: 8px;
  }
  .primary {
    font-weight: 600;
  }
</style>
