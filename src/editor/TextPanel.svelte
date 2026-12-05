<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { onMount } from "svelte";

  /** `source` : l'image à lire, en PNG ; `zone` : seule la partie choisie. */
  let { source, zone, close }: { source: Promise<Uint8Array>; zone: boolean; close: () => void } = $props();

  let text = $state("");
  let reading = $state(true);
  let error = $state("");
  let copied = $state(false);
  let field = $state<HTMLTextAreaElement>();

  onMount(() => {
    source
      .then((png) => invoke<string>("recognize_text", png))
      .then(
        (found) => (text = found),
        (e) => (error = `Lecture impossible : ${e}`),
      )
      .finally(() => (reading = false));
  });

  /** La partie surlignée, à défaut tout le texte. */
  async function copy() {
    const part = field ? field.value.slice(field.selectionStart, field.selectionEnd) : "";
    try {
      await invoke("copy_text", { text: part || text });
      copied = true;
      error = "";
    } catch (e) {
      error = `Copie impossible : ${e}`;
    }
  }

  function key(e: KeyboardEvent) {
    if (e.key !== "Escape") return;
    e.stopPropagation();
    close();
  }
</script>

<div class="panel" role="dialog" aria-label="Texte de l'image" tabindex="-1" onkeydown={key}>
  <header>
    <strong>{zone ? "Texte de la zone" : "Texte de l'image"}</strong>
    <button class="close" aria-label="Fermer" title="Fermer (Échap)" onclick={close}>✕</button>
  </header>
  {#if reading}
    <p role="status">Lecture du texte…</p>
  {:else if text}
    <textarea bind:this={field} bind:value={text} aria-label="Texte reconnu, modifiable" spellcheck="false" oninput={() => (copied = false)}></textarea>
    <footer>
      <span role="status">{copied ? "Copié" : "Surlignez pour ne copier qu'une partie"}</span>
      <button class="copy" onclick={copy}>Copier</button>
    </footer>
  {:else if !error}
    <p>Aucun texte trouvé.</p>
  {/if}
  {#if error}<p class="error" role="alert">{error}</p>{/if}
</div>

<style>
  .panel {
    position: absolute;
    top: 12px;
    right: 12px;
    z-index: 4;
    display: flex;
    flex-direction: column;
    gap: 10px;
    box-sizing: border-box;
    width: min(380px, calc(100% - 24px));
    max-height: calc(100% - 70px);
    padding: 12px;
    border: 1px solid rgb(var(--ink) / 12%);
    border-radius: 12px;
    background: var(--popup);
    box-shadow: 0 14px 44px var(--shadow);
    cursor: default;
  }
  header,
  footer {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
  }
  textarea {
    height: 320px;
    min-height: 60px;
    padding: 8px 10px;
    border: 1px solid rgb(var(--ink) / 12%);
    border-radius: 8px;
    background: var(--panel);
    color: inherit;
    font: inherit;
    line-height: 1.45;
    resize: none;
    user-select: text;
    -webkit-user-select: text;
  }
  button {
    border: 0;
    color: inherit;
    font: inherit;
    cursor: pointer;
  }
  .close {
    background: transparent;
    color: var(--muted);
  }
  .copy {
    padding: 7px 16px;
    border-radius: 8px;
    background: #0a6cd6;
    color: #fff;
    font-weight: 600;
  }
  p {
    margin: 0;
  }
  span {
    color: var(--muted);
    font-size: 12px;
  }
  .error {
    color: var(--danger);
  }
</style>
