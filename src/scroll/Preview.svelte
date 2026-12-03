<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { getCurrentWebviewWindow } from "@tauri-apps/api/webviewWindow";
  import { onMount } from "svelte";

  type Status = { height: number; steps: number; paused: boolean };

  let url = $state("");
  let status = $state<Status>({ height: 0, steps: 0, paused: false });
  let finishing = $state(false);

  function finish() {
    finishing = true;
    invoke("finish_scroll").catch(() => (finishing = false));
  }
  let view: HTMLDivElement;
  /** Une seule lecture à la fois : les pas rapides se regroupent. */
  let loading: Promise<void> | null = null;
  let again = false;

  async function load() {
    if (loading) {
      again = true;
      return;
    }
    loading = (async () => {
      do {
        again = false;
        const [next, bytes] = await Promise.all([invoke<Status>("scroll_status"), invoke<ArrayBuffer>("scroll_preview")]);
        status = next;
        if (!bytes.byteLength) continue;
        const previous = url;
        url = URL.createObjectURL(new Blob([bytes], { type: "image/png" }));
        if (previous) URL.revokeObjectURL(previous);
      } while (again);
    })().finally(() => (loading = null));
  }

  /** Toujours la fin de l'image : là où arrive le contenu nouveau. */
  const follow = () => view && (view.scrollTop = view.scrollHeight);

  onMount(() => {
    const unlisten = getCurrentWebviewWindow().listen("scroll-progress", () => void load());
    void load();
    return () => void unlisten.then((stop) => stop());
  });
</script>

<div class="panel">
  <header>
    <svg class="logo" width="26" height="26" viewBox="0 0 32 32" role="img" aria-label="SnapScreen">
      <defs><linearGradient id="logo" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#3b97ff" /><stop offset="1" stop-color="#0a56c8" /></linearGradient></defs>
      <rect width="32" height="32" rx="9" fill="url(#logo)" />
      <path d="M9 13V11a2 2 0 0 1 2-2h2M19 9h2a2 2 0 0 1 2 2v2M23 19v2a2 2 0 0 1-2 2h-2M13 23h-2a2 2 0 0 1-2-2v-2" fill="none" stroke="#fff" stroke-width="2" stroke-linecap="round" />
      <circle cx="16" cy="16" r="2.6" fill="#fff" />
    </svg>
    <div class="title">
      <strong>SnapScreen</strong>
      <span class:paused={status.paused}>
        <span class="dot" aria-hidden="true"></span>
        {status.paused ? "Défilement en pause" : "Défilement en cours"}
      </span>
    </div>
  </header>
  <div class="view" bind:this={view}>
    {#if url}
      <img src={url} alt="Aperçu de la capture" onload={follow} />
    {:else}
      <p>Préparation…</p>
    {/if}
  </div>
  <footer>
    <span class="size">
      {status.height ? `${status.height.toLocaleString("fr")} px · ${status.steps} défilement${status.steps > 1 ? "s" : ""}` : "Première image…"}
    </span>
    <span>{status.paused ? "Terminez pour ouvrir la capture" : "La page défile seule · bouger la souris met en pause"}</span>
    <button class="finish" disabled={finishing} onclick={finish}>
      {finishing ? "Enregistrement…" : "Terminer la capture"}
    </button>
  </footer>
</div>

<style>
  :global(html, body) {
    height: 100%;
    margin: 0;
    overflow: hidden;
    background: #f6f6f8;
    color: #1d1d22;
    font: 12px -apple-system, BlinkMacSystemFont, system-ui, sans-serif;
    -webkit-font-smoothing: antialiased;
    user-select: none;
    cursor: default;
  }
  .panel {
    display: flex;
    flex-direction: column;
    height: 100%;
    box-sizing: border-box;
    padding: 10px;
    gap: 8px;
  }
  header {
    display: flex;
    align-items: center;
    gap: 9px;
  }
  .logo {
    flex: none;
  }
  .title {
    display: flex;
    flex-direction: column;
    gap: 1px;
  }
  .title strong {
    font-size: 13px;
  }
  .title span {
    display: flex;
    align-items: center;
    gap: 5px;
    color: #55555d;
  }
  .paused .dot {
    background: #f5a524;
    animation: none;
  }
  .dot {
    width: 8px;
    height: 8px;
    border-radius: 50%;
    background: #e5484d;
    animation: pulse 1.2s ease-in-out infinite;
  }
  @keyframes pulse {
    50% {
      opacity: 0.3;
    }
  }
  .view {
    flex: 1;
    min-height: 0;
    overflow: hidden;
    border: 1px solid rgb(0 0 0 / 10%);
    border-radius: 8px;
    background: white;
  }
  img {
    display: block;
    width: 100%;
  }
  p {
    margin: 16px;
    color: #6b6b73;
    text-align: center;
  }
  footer {
    display: flex;
    flex-direction: column;
    gap: 2px;
    color: #6b6b73;
  }
  .finish {
    height: 32px;
    margin-top: 6px;
    border: 0;
    border-radius: 8px;
    background: #0a84ff;
    color: white;
    font: inherit;
    font-size: 13px;
    font-weight: 600;
    cursor: pointer;
  }
  .finish:hover:enabled {
    background: #0070e0;
  }
  .finish:disabled {
    opacity: 0.6;
    cursor: default;
  }
  .size {
    color: #1d1d22;
    font-weight: 600;
    font-variant-numeric: tabular-nums;
  }
</style>
