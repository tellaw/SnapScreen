<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { onMount } from "svelte";

  let remaining = $state(Number(new URLSearchParams(location.search).get("seconds") ?? 0));

  // Affichage seulement : c'est le cœur qui déclenche la capture.
  onMount(() => {
    const timer = setInterval(() => (remaining = Math.max(0, remaining - 1)), 1000);
    return () => clearInterval(timer);
  });
</script>

<svelte:window onkeydown={(e) => e.key === "Escape" && invoke("cancel_selection")} />

<main>
  <strong role="timer">{remaining}</strong>
  <button onclick={() => invoke("cancel_selection")}>Annuler</button>
</main>

<style>
  :global(html, body) {
    margin: 0;
    overflow: hidden;
    background: #1c1c1e;
    color: #fff;
    font: 13px system-ui, sans-serif;
    user-select: none;
    -webkit-user-select: none;
  }
  main {
    display: flex;
    align-items: center;
    justify-content: space-between;
    height: 100vh;
    padding: 0 16px;
  }
  strong {
    font-size: 32px;
    font-variant-numeric: tabular-nums;
  }
  button {
    padding: 6px 12px;
    border: 0;
    border-radius: 6px;
    background: #444;
    color: #fff;
    font: inherit;
    cursor: pointer;
  }
</style>
