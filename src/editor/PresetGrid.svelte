<script lang="ts">
  import { PRESET_GROUPS, type Preset } from "./model/presets";

  interface Props {
    active: string | undefined;
    pick: (preset: Preset) => void;
  }
  let { active, pick }: Props = $props();
</script>

{#each PRESET_GROUPS as group (group.title)}
  <div class="grid" role="group" aria-label={group.title}>
    {#each group.presets as p (p.id)}
      <button class:active={active === p.id} aria-pressed={active === p.id} aria-label={p.label} title={p.label} onclick={() => pick(p)}>
        <svg viewBox="0 0 56 38" aria-hidden="true">
          {#if p.framed}
            <rect x="5" y="6" width="46" height="26" rx="9" fill={p.look.fill} stroke={p.look.stroke} stroke-width="3.300" />
            <text x="28" y="19.500" font-size="15" fill={p.look.textColor}>Abc</text>
          {:else}
            <text x="28" y="20" font-size="21" fill={p.look.textColor} stroke={p.look.stroke} stroke-width="6">Abc</text>
          {/if}
        </svg>
      </button>
    {/each}
  </div>
{/each}

<style>
  .grid {
    display: grid;
    grid-template-columns: repeat(4, 1fr);
    gap: 6px;
  }
  .grid + .grid {
    margin-top: 10px;
  }
  button {
    display: flex;
    padding: 0;
    border: 1.5px solid transparent;
    border-radius: 10px;
    /* Un gris moyen : le blanc et les teintes sombres y restent lisibles. */
    background: #6c6c74;
    cursor: pointer;
  }
  button:hover {
    background: #7a7a83;
  }
  button.active {
    border-color: #fff;
    box-shadow: 0 0 0 2px #3d8fe6;
  }
  svg {
    width: 100%;
    filter: drop-shadow(0 1px 2px rgb(0 0 0 / 35%));
  }
  text {
    font-family: system-ui, -apple-system, sans-serif;
    font-weight: 800;
    text-anchor: middle;
    dominant-baseline: central;
    paint-order: stroke;
    stroke-linejoin: round;
  }
</style>
