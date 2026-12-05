<script lang="ts">
  import { COLORS } from "./model/style";

  let { value, nullable = false, pick }: { value: string | null; nullable?: boolean; pick: (color: string | null) => void } = $props();
</script>

<div class="swatches">
  {#each COLORS as color (color)}
    <button class="swatch" class:active={value === color} style:background={color} aria-label="Couleur {color}" onclick={() => pick(color)}></button>
  {/each}
  <input type="color" aria-label="Autre couleur" title="Autre couleur" value={value ?? "#e5484d"} onchange={(e) => pick(e.currentTarget.value)} />
  {#if nullable}
    <button class="swatch none" class:active={value === null} aria-label="Aucune couleur" title="Aucune couleur" onclick={() => pick(null)}></button>
  {/if}
</div>

<style>
  .swatches {
    display: grid;
    grid-template-columns: repeat(5, 24px);
    gap: 10px;
    padding: 10px;
    border: 1px solid rgb(var(--ink) / 12%);
    border-radius: 12px;
    background: var(--popup);
    box-shadow: 0 8px 22px var(--shadow);
  }
  .swatch,
  input {
    width: 24px;
    height: 24px;
    padding: 0;
    border: 1px solid rgb(128 128 128 / 50%);
    border-radius: 7px;
    cursor: pointer;
  }
  input {
    overflow: hidden;
    background: conic-gradient(#e5484d, #ffd60a, #30a46c, #0090ff, #8e4ec6, #e5484d);
    opacity: 0.9;
  }
  input::-webkit-color-swatch-wrapper,
  input::-webkit-color-swatch {
    opacity: 0;
  }
  .none {
    background: linear-gradient(135deg, var(--control) 45%, #ff6b6b 45% 55%, var(--control) 55%);
  }
  .active {
    outline: 2px solid #3d8fe6;
    outline-offset: 2px;
  }
</style>
