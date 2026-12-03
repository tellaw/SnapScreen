<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";

  let { name }: { name: string } = $props();

  let url = $state("");
  let failed = $state(false);

  /** La vignette n'est calculée que lorsqu'elle approche de la partie visible. */
  function load(node: HTMLElement) {
    let alive = true;
    const observer = new IntersectionObserver(
      async ([entry]) => {
        if (!entry?.isIntersecting) return;
        observer.disconnect();
        try {
          const bytes = await invoke<ArrayBuffer>("capture_thumbnail", { name });
          if (alive) url = URL.createObjectURL(new Blob([bytes], { type: "image/png" }));
        } catch {
          failed = true;
        }
      },
      { rootMargin: "200px" },
    );
    observer.observe(node);
    return {
      destroy() {
        alive = false;
        observer.disconnect();
        if (url) URL.revokeObjectURL(url);
      },
    };
  }
</script>

<span use:load>
  {#if url}
    <img src={url} alt="" />
  {:else if failed}
    Aperçu indisponible
  {/if}
</span>

<style>
  span {
    display: flex;
    align-items: center;
    justify-content: center;
    width: 100%;
    height: 100%;
  }
  img {
    max-width: 100%;
    max-height: 100%;
    object-fit: contain;
  }
</style>
