<script lang="ts">
  import { onMount, untrack } from "svelte";
  import { LIMIT, UNITS, fits, fromPixels, isPhysical, toPixels, type Size, type Unit } from "./model/resize";

  /** `current` : la taille de l'image montrée, en pixels. */
  let { current, apply, close }: { current: Size; apply: (size: Size) => void; close: () => void } = $props();

  const original = untrack(() => current);
  let unit = $state<Unit>((localStorage.getItem("resize.unit") as Unit | null) ?? "px");
  let dpi = $state(Number(localStorage.getItem("resize.dpi")) || 144);
  let locked = $state(localStorage.getItem("resize.locked") !== "no");
  /** La taille visée, en pixels non arrondis : changer d'unité ne la dérive pas. */
  let target = $state.raw<Size>(original);
  let first = $state<HTMLInputElement>();

  const size = $derived({ width: Math.round(target.width), height: Math.round(target.height) });
  const valid = $derived(fits(size));
  const unchanged = $derived(size.width === original.width && size.height === original.height);

  onMount(() => first?.select());

  const shown = (side: keyof Size) => (target[side] ? fromPixels(target[side], unit, original[side], dpi) : "");

  function type(side: keyof Size, value: number) {
    const pixels = Number.isFinite(value) && value > 0 ? toPixels(value, unit, original[side], dpi) : 0;
    const other = side === "width" ? "height" : "width";
    target = { ...target, [side]: pixels, ...(locked && pixels ? { [other]: (pixels * original[other]) / original[side] } : {}) };
  }

  function lock(on: boolean) {
    locked = on;
    // Les proportions retrouvées partent de la largeur saisie.
    if (on) type("width", Number(shown("width")));
  }

  function resolution(value: number) {
    if (!(value > 0)) return;
    // La taille imprimée saisie reste la même : ce sont les pixels qui changent.
    target = { width: (target.width * value) / dpi, height: (target.height * value) / dpi };
    dpi = value;
  }

  function submit(e: SubmitEvent) {
    e.preventDefault();
    if (!valid || unchanged) return;
    localStorage.setItem("resize.unit", unit);
    localStorage.setItem("resize.dpi", String(dpi));
    localStorage.setItem("resize.locked", locked ? "yes" : "no");
    apply(size);
  }

  function key(e: KeyboardEvent) {
    if (e.key !== "Escape") return;
    e.preventDefault();
    e.stopPropagation();
    close();
  }
</script>

<svelte:window onkeydowncapture={key} />

<div class="veil" role="dialog" aria-modal="true" aria-label="Redimensionner l'image" tabindex="-1" onpointerdown={(e) => e.target === e.currentTarget && close()}>
  <form novalidate onsubmit={submit}>
    <h2>Redimensionner</h2>
    <label>
      <span>Unité</span>
      <select bind:value={unit}>
        {#each UNITS as choice (choice.id)}<option value={choice.id}>{choice.label}</option>{/each}
      </select>
    </label>
    <label>
      <span>Largeur</span>
      <input bind:this={first} type="number" min="0" step="any" value={shown("width")} oninput={(e) => type("width", e.currentTarget.valueAsNumber)} />
    </label>
    <label>
      <span>Hauteur</span>
      <input type="number" min="0" step="any" value={shown("height")} oninput={(e) => type("height", e.currentTarget.valueAsNumber)} />
    </label>
    {#if isPhysical(unit)}
      <label>
        <span>Résolution (ppp)</span>
        <input type="number" min="1" step="1" value={dpi} onchange={(e) => resolution(e.currentTarget.valueAsNumber)} />
      </label>
    {/if}
    <label class="check">
      <input type="checkbox" checked={locked} onchange={(e) => lock(e.currentTarget.checked)} />
      Garder les proportions
    </label>
    <p class:error={!valid} role="status">
      {#if valid}
        {original.width} × {original.height} px → <strong>{size.width} × {size.height} px</strong>
      {:else}
        Chaque côté doit aller de 1 à {LIMIT} px, pour 100 millions de pixels au plus.
      {/if}
    </p>
    <p class="note">L'image est réécrite ; l'original part à la corbeille.</p>
    <footer>
      <button type="button" onclick={close}>Annuler</button>
      <button type="submit" class="apply" disabled={!valid || unchanged}>Redimensionner</button>
    </footer>
  </form>
</div>

<style>
  .veil {
    position: fixed;
    inset: 0;
    z-index: 10;
    display: grid;
    place-items: center;
    background: rgb(0 0 0 / 35%);
    cursor: default;
  }
  form {
    display: flex;
    flex-direction: column;
    gap: 10px;
    box-sizing: border-box;
    width: min(340px, calc(100% - 24px));
    max-height: calc(100% - 24px);
    overflow-y: auto;
    padding: 18px;
    border: 1px solid rgb(var(--ink) / 12%);
    border-radius: 14px;
    background: var(--popup);
    box-shadow: 0 14px 44px var(--shadow);
  }
  h2 {
    margin: 0 0 2px;
    font-size: 16px;
  }
  label {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
  }
  .check {
    justify-content: flex-start;
    gap: 8px;
  }
  select,
  input[type="number"] {
    box-sizing: border-box;
    width: 160px;
    height: 32px;
    padding: 0 8px;
    border: 1px solid rgb(var(--ink) / 12%);
    border-radius: 8px;
    background: var(--control);
    color: inherit;
    font: inherit;
  }
  input[type="checkbox"] {
    margin: 0;
    accent-color: #0a6cd6;
  }
  p {
    margin: 0;
  }
  .note {
    color: var(--muted);
    font-size: 12px;
  }
  .error {
    color: var(--danger);
  }
  footer {
    display: flex;
    justify-content: flex-end;
    gap: 8px;
    margin-top: 4px;
  }
  button {
    padding: 8px 16px;
    border: 0;
    border-radius: 8px;
    background: var(--control);
    color: inherit;
    font: inherit;
    cursor: pointer;
  }
  .apply {
    background: #0a6cd6;
    color: #fff;
    font-weight: 600;
  }
  button:disabled {
    opacity: 0.4;
    cursor: default;
  }
</style>
