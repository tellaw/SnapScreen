<script lang="ts">
  import { familyOf, type Favorite } from "./model/favorites";
  import { ICONS } from "./tools";

  interface Props {
    favorites: Favorite[];
    canSave: boolean;
    save: (name: string) => void;
    pick: (favorite: Favorite) => void;
    forget: (id: string) => void;
  }
  let { favorites, canSave, save, pick, forget }: Props = $props();

  let naming = $state(false);
  let name = $state("");

  function confirm() {
    save(name);
    naming = false;
    name = "";
  }

  const focus = (node: HTMLInputElement) => node.focus();
</script>

{#if favorites.length}
  <div class="grid">
    {#each favorites as f (f.id)}
      {@const s = f.style}
      <div class="tile">
        <button class="apply" title={f.name} aria-label="Appliquer le style « {f.name} »" onclick={() => pick(f)}>
          <svg viewBox="0 0 56 38" aria-hidden="true">
            {#if f.tool === "text"}
              <text x="28" y="20" font-size="20" fill={s.textColor} stroke={s.stroke ?? "none"} stroke-width={s.stroke ? Math.min(6, s.strokeWidth / 2) : 0}>Abc</text>
            {:else if familyOf(f.tool) === "text"}
              <rect x="5" y="6" width="46" height="26" rx={Math.min(13, (s.radius / Math.max(1, s.fontSize)) * 14)} fill={s.fill ?? "none"} stroke={s.stroke ?? "none"} stroke-width={Math.min(5, s.strokeWidth / 2)} />
              <text x="28" y="19.500" font-size="15" fill={s.textColor}>Abc</text>
            {:else}
              <g transform="translate(13 4) scale(1.250)">
                <path d={ICONS[f.tool]} fill={s.fill ?? "none"} stroke={s.stroke ?? "none"} stroke-width={Math.min(4, Math.max(1.2, s.strokeWidth / 3))} stroke-linecap="round" stroke-linejoin="round" />
              </g>
            {/if}
          </svg>
          <span>{f.name}</span>
        </button>
        <button class="forget" aria-label="Oublier le style « {f.name} »" title="Oublier" onclick={() => forget(f.id)}>×</button>
      </div>
    {/each}
  </div>
{/if}

{#if canSave}
  {#if naming}
    <div class="naming">
      <input use:focus aria-label="Nom du style" placeholder="Nom du style" maxlength="40" bind:value={name}
        onkeydown={(e) => {
          if (e.key === "Enter") confirm();
          else if (e.key === "Escape") naming = false;
        }} />
      <button class="wide ok" onclick={confirm}>OK</button>
    </div>
  {:else}
    <button class="wide" onclick={() => (naming = true)}>+ Enregistrer ce style</button>
  {/if}
{/if}

<style>
  .grid {
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    gap: 6px;
    margin-bottom: 8px;
  }
  .tile {
    position: relative;
    min-width: 0;
  }
  button {
    border: 0;
    color: inherit;
    font: inherit;
    cursor: pointer;
  }
  .apply {
    display: flex;
    flex-direction: column;
    width: 100%;
    padding: 0 0 3px;
    border-radius: 10px;
    background: #6c6c74;
  }
  .apply:hover {
    background: #7a7a83;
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
  span {
    overflow: hidden;
    padding: 0 5px;
    color: #fff;
    font-size: 11px;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .forget {
    position: absolute;
    top: -4px;
    right: -4px;
    display: none;
    width: 18px;
    height: 18px;
    padding: 0;
    border-radius: 50%;
    background: var(--panel);
    line-height: 18px;
  }
  .tile:hover .forget,
  .forget:focus-visible {
    display: block;
  }
  .wide,
  input {
    height: 32px;
    border-radius: 8px;
    background: var(--control);
  }
  .wide {
    width: 100%;
    font-weight: 500;
  }
  .naming {
    display: flex;
    gap: 6px;
  }
  input {
    flex: 1;
    min-width: 0;
    padding: 0 8px;
    border: 0;
    color: var(--text);
    font: inherit;
  }
  .ok {
    width: 48px;
  }
</style>
