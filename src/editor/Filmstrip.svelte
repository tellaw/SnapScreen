<script lang="ts">
  import { KINDS, type Capture } from "../library/filter";
  import Thumbnail from "../library/Thumbnail.svelte";

  interface Props {
    open: boolean;
    toggle: () => void;
    captures: Capture[];
    current: string;
    show: (name: string) => void;
    error: string;
  }
  let { open, toggle, captures, current, show, error }: Props = $props();

  const date = new Intl.DateTimeFormat("fr-FR", { dateStyle: "medium", timeStyle: "short" });
  const label = (c: Capture) => `${c.title || (c.kind ? KINDS[c.kind] : "Capture")} · ${date.format(c.created_at)}`;

  /** La capture ouverte reste en vue. */
  function reveal(node: HTMLElement, active: boolean) {
    const into = (on: boolean) => on && node.scrollIntoView({ block: "nearest", inline: "nearest" });
    into(active);
    return { update: into };
  }

  /** Avec une molette ordinaire, la bande défile aussi. */
  function wheel(e: WheelEvent & { currentTarget: HTMLElement }) {
    if (Math.abs(e.deltaY) > Math.abs(e.deltaX)) e.currentTarget.scrollLeft += e.deltaY;
  }
</script>

<section aria-label="Miniatures de la bibliothèque">
  <button class="toggle" aria-expanded={open} onclick={toggle}>
    <svg class:open width="14" height="14" viewBox="0 0 24 24" aria-hidden="true"><path d="M6 15l6-6 6 6" /></svg>
    Miniatures{open && captures.length ? ` (${captures.length})` : ""}
  </button>
  {#if open}
    {#if error}<p role="alert">{error}</p>{/if}
    <div class="strip" onwheel={wheel}>
      <!-- La taille entre dans la clé : une image recadrée refait sa vignette. -->
      {#each captures as c (`${c.name} ${c.width}x${c.height}`)}
        <button class="item" class:active={c.name === current} aria-current={c.name === current} aria-label={label(c)} title={label(c)} use:reveal={c.name === current} onclick={() => show(c.name)}>
          <Thumbnail name={c.name} />
        </button>
      {/each}
    </div>
  {/if}
</section>

<style>
  section {
    flex: none;
    border-top: 1px solid rgb(var(--ink) / 8%);
    background: var(--panel);
  }
  button {
    border: 0;
    color: inherit;
    font: inherit;
    cursor: pointer;
  }
  button:focus-visible {
    outline: 2px solid #3d8fe6;
    outline-offset: -2px;
  }
  .toggle {
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 6px;
    width: 100%;
    height: 26px;
    background: transparent;
    color: var(--muted);
    font-size: 12px;
    font-weight: 600;
  }
  .toggle:hover {
    background: rgb(var(--ink) / 5%);
    color: var(--text);
  }
  svg {
    fill: none;
    stroke: currentColor;
    stroke-width: 2;
    stroke-linecap: round;
    stroke-linejoin: round;
  }
  svg.open {
    transform: rotate(180deg);
  }
  .strip {
    display: flex;
    gap: 8px;
    padding: 4px 12px 12px;
    overflow-x: auto;
  }
  .item {
    flex: none;
    box-sizing: border-box;
    width: 124px;
    height: 80px;
    padding: 4px;
    overflow: hidden;
    border: 2px solid transparent;
    border-radius: 9px;
    background: var(--canvas);
    color: var(--muted);
    font-size: 11px;
  }
  .item:hover {
    background: var(--control-hover);
  }
  .item.active {
    border-color: #0a84ff;
  }
  p {
    margin: 0;
    padding: 0 12px 6px;
    color: var(--danger);
  }
</style>
