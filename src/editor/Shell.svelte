<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { onMount } from "svelte";
  import { onMenu } from "../lib/menu";
  import type { Capture } from "../library/filter";
  import Editor from "./Editor.svelte";
  import Filmstrip from "./Filmstrip.svelte";

  let editor = $state<ReturnType<typeof Editor>>();
  /** Recrée l'éditeur : chaque capture repart d'un état neuf. */
  let visit = $state(0);
  let current = $state("");
  let captures = $state.raw<Capture[]>([]);
  // Dépliée tant qu'on ne l'a pas repliée.
  let open = $state(localStorage.getItem("filmstrip") !== "closed");
  let switching = false;
  let error = $state("");

  async function refresh() {
    if (!open) return;
    try {
      [current, captures] = await Promise.all([invoke<string>("editor_capture"), invoke<Capture[]>("list_captures")]);
      error = "";
    } catch (e) {
      error = String(e);
    }
  }

  function toggle() {
    open = !open;
    localStorage.setItem("filmstrip", open ? "open" : "closed");
    void refresh();
  }

  async function show(name: string) {
    if (switching || name === current) return;
    switching = true;
    try {
      if (!(await editor!.leave())) return;
      let refused = "";
      await invoke("switch_capture", { name }).catch((e) => (refused = String(e)));
      // Refusée ou non, l'éditeur quitté est remplacé : il n'écrit plus.
      visit++;
      await refresh();
      if (refused) error = refused;
    } finally {
      switching = false;
    }
  }

  onMount(() => {
    void refresh();
    return onMenu((action) => (action === "thumbnails" ? toggle() : editor?.command(action)));
  });
</script>

<!-- Une capture a pu être prise ou importée pendant qu'on était ailleurs. -->
<svelte:window onfocus={refresh} />

<div class="shell">
  {#key visit}
    <Editor bind:this={editor} libraryChanged={refresh} />
  {/key}
  <Filmstrip {open} {toggle} {captures} {current} {show} {error} />
</div>

<style>
  .shell {
    display: flex;
    flex-direction: column;
    height: 100vh;
  }
</style>
