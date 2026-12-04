<script lang="ts">
  import { HANDLES, dragged, sameBox, type Handle } from "./model/crop";
  import type { Box } from "./model/document";

  /**
   * Cadre posé sur l'image de l'éditeur. `area` : la partie montrée, en pixels de
   * l'image ; `at` et `zoom` : sa place à l'écran ; `box` : le recadrage en attente.
   */
  let { area, at, zoom, box, change }: {
    area: Box;
    at: { x: number; y: number };
    zoom: number;
    box: Box | null;
    change: (box: Box | null) => void;
  } = $props();

  const NAMES: Record<Handle, string> = {
    nw: "coin haut gauche", n: "bord haut", ne: "coin haut droit", e: "bord droit",
    se: "coin bas droit", s: "bord bas", sw: "coin bas gauche", w: "bord gauche",
  };

  let grip: { handle: Handle; x: number; y: number; from: Box } | null = null;

  const kept = $derived(box ?? area);
  const place = (b: Box) => `left:${(b.x - area.x) * zoom}px;top:${(b.y - area.y) * zoom}px;width:${b.width * zoom}px;height:${b.height * zoom}px`;

  const apply = (next: Box) => change(sameBox(next, area) ? null : next);

  function start(e: PointerEvent, handle: Handle) {
    e.preventDefault();
    e.stopPropagation();
    (e.currentTarget as Element).setPointerCapture(e.pointerId);
    grip = { handle, x: e.clientX, y: e.clientY, from: { ...kept } };
  }

  function move(e: PointerEvent) {
    if (grip) apply(dragged(grip.from, grip.handle, (e.clientX - grip.x) / zoom, (e.clientY - grip.y) / zoom, area));
  }

  const stop = () => (grip = null);

  /** Au clavier : les flèches déplacent la poignée d'un pixel, dix avec Maj. */
  function nudge(e: KeyboardEvent, handle: Handle) {
    if (!e.key.startsWith("Arrow")) return;
    e.preventDefault();
    e.stopPropagation();
    const d = e.shiftKey ? 10 : 1;
    const dx = e.key === "ArrowLeft" ? -d : e.key === "ArrowRight" ? d : 0;
    const dy = e.key === "ArrowUp" ? -d : e.key === "ArrowDown" ? d : 0;
    apply(dragged(kept, handle, dx, dy, area));
  }
</script>

<div class="frame" style="left:{at.x}px;top:{at.y}px;width:{area.width * zoom}px;height:{area.height * zoom}px">
  <div class="shade"><div style={place(kept)}></div></div>
  <div class="kept" style={place(kept)}>
    {#each HANDLES as handle (handle)}
      <button class="handle {handle}" aria-label="Recadrer : {NAMES[handle]}"
        onpointerdown={(e) => start(e, handle)} onpointermove={move} onpointerup={stop} onpointercancel={stop}
        onkeydown={(e) => nudge(e, handle)}></button>
    {/each}
  </div>
</div>

<style>
  /* Seules les poignées captent la souris : on annote à travers le cadre. */
  .frame {
    position: absolute;
    pointer-events: none;
  }
  /* La partie retirée est grisée, sans déborder de l'image. */
  .shade {
    position: absolute;
    inset: 0;
    overflow: hidden;
  }
  .shade div {
    position: absolute;
    box-shadow: 0 0 0 99999px rgb(110 110 110 / 78%);
  }
  .kept {
    position: absolute;
    outline: 2px solid #0a84ff;
  }
  .handle {
    position: absolute;
    width: 13px;
    height: 13px;
    padding: 0;
    border: 2px solid #0a84ff;
    border-radius: 50%;
    background: #fff;
    transform: translate(-50%, -50%);
    pointer-events: auto;
    touch-action: none;
  }
  /* La zone sensible dépasse le point. */
  .handle::after {
    position: absolute;
    inset: -5px;
    content: "";
  }
  .nw { left: 0; top: 0; cursor: nwse-resize; }
  .n { left: 50%; top: 0; cursor: ns-resize; }
  .ne { left: 100%; top: 0; cursor: nesw-resize; }
  .e { left: 100%; top: 50%; cursor: ew-resize; }
  .se { left: 100%; top: 100%; cursor: nwse-resize; }
  .s { left: 50%; top: 100%; cursor: ns-resize; }
  .sw { left: 0; top: 100%; cursor: nesw-resize; }
  .w { left: 0; top: 50%; cursor: ew-resize; }
</style>
