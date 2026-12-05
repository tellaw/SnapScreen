<script lang="ts">
  import FavoriteList from "./FavoriteList.svelte";
  import { type Field, variantsOf } from "./fields";
  import Icon from "./Icon.svelte";
  import type { Item, Style } from "./model/document";
  import type { Favorite } from "./model/favorites";
  import type { Preset } from "./model/presets";
  import { FONTS, SHADOWS, SOFT } from "./model/style";
  import PresetGrid from "./PresetGrid.svelte";
  import Slider from "./Slider.svelte";
  import Swatches from "./Swatches.svelte";
  import { LABELS, STAMPS, toolOf, type Tool } from "./tools";

  export interface Extras {
    block: number;
    dim: number;
    magnification: number;
    /** Forme de la loupe. */
    lens: "rect" | "ellipse";
    symbol: string;
  }
  interface Props {
    /** Genre décrit : celui de la sélection, sinon de l'outil. */
    kind: Tool;
    /** Cadre appliqué aux prochains textes. */
    frame: Tool;
    count: number;
    fields: Field[];
    style: Style;
    extras: Extras;
    items: Item[];
    selected: string[];
    cropped: boolean;
    /** Mise en forme toute prête que porte le texte. */
    preset: string | undefined;
    applyPreset: (preset: Preset) => void;
    favorites: Favorite[];
    canSave: boolean;
    saveFavorite: (name: string) => void;
    applyFavorite: (favorite: Favorite) => void;
    forgetFavorite: (id: string) => void;
    setStyle: (change: Partial<Style>, live?: boolean) => void;
    setExtra: (change: Partial<Extras>, live?: boolean) => void;
    setVariant: (tool: Tool) => void;
    duplicate: () => void;
    remove: () => void;
    uncrop: () => void;
    pickLayer: (id: string, add: boolean) => void;
    shiftLayer: (id: string, by: 1 | -1) => void;
  }
  let { kind, frame, count, fields, style, extras, items, selected, cropped, preset, applyPreset, favorites, canSave, saveFavorite, applyFavorite, forgetFavorite, setStyle, setExtra, setVariant, duplicate, remove, uncrop, pickLayer, shiftLayer }: Props = $props();

  const COLOR_FIELDS = [
    { id: "fill", label: "Fond", nullable: true },
    { id: "stroke", label: "Contour", nullable: true },
    { id: "textColor", label: "Texte", nullable: false },
  ] as const;
  let open = $state<"fill" | "stroke" | "textColor" | null>(null);
  let layers = $state(false);

  const has = (f: Field) => fields.includes(f);
  const colors = $derived(COLOR_FIELDS.filter((c) => fields.includes(c.id)));
  const variants = $derived(count > 1 ? [] : variantsOf(kind));
  const framing = $derived(variants.includes("text"));
  const shownKind = $derived(kind === "text" && count === 0 ? frame : kind);
  const title = $derived(count > 1 ? `${count} objets` : kind === "select" ? "Sélection" : LABELS[kind]);
  const shadow = (change: Partial<NonNullable<Style["shadow"]>>, live: boolean) => setStyle({ shadow: { ...(style.shadow ?? SOFT), ...change } }, live);
  const describe = (item: Item) => ("text" in item && item.text.trim() ? item.text.trim().split("\n")[0] : LABELS[toolOf(item)]);

  $effect(() => {
    void kind;
    open = null;
  });
</script>

<!-- Les boutons ne prennent pas le focus : la saisie de texte continue pendant un changement de style. -->
<!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
<aside aria-label="Inspecteur" onmousedown={(e) => (e.target as HTMLElement).closest("button") && e.preventDefault()}>
  <header>
    <span class="kind"><Icon name={kind === "select" ? "select" : kind} size={20} /></span>
    <h2>{title}</h2>
    {#if count}
      <button class="small" aria-label="Dupliquer l'objet" title="Dupliquer (⌘D)" onclick={duplicate}><Icon name="duplicate" size={16} /></button>
      <button class="small danger" aria-label="Supprimer" title="Supprimer (⌫)" onclick={remove}><Icon name="trash" size={16} /></button>
    {/if}
  </header>

  <div class="body">
    {#if favorites.length || canSave}
      <section>
        <h3>Mes styles</h3>
        <FavoriteList {favorites} {canSave} save={saveFavorite} pick={applyFavorite} forget={forgetFavorite} />
      </section>
    {/if}

    {#if framing}
      <section>
        <h3>Mises en forme</h3>
        <PresetGrid active={preset} pick={applyPreset} />
      </section>
    {/if}

    {#if variants.length}
      <section>
        <h3>{framing ? "Cadre autour du texte" : "Style"}</h3>
        <div class="variants" class:grid={framing}>
          {#each variants as v (v)}
            {@const name = v === "text" ? "Aucun cadre" : LABELS[v]}
            <button class:active={v === shownKind} aria-pressed={v === shownKind} aria-label="Style : {name}" title={name} onclick={() => setVariant(v)}><Icon name={v === "text" ? "none" : v} size={20} /></button>
          {/each}
        </div>
      </section>
    {/if}

    {#if has("symbol")}
      <section>
        <h3>Tampon</h3>
        <div class="stamps">
          {#each STAMPS as s (s)}
            <button class:active={extras.symbol === s} aria-pressed={extras.symbol === s} onclick={() => setExtra({ symbol: s })}>{s}</button>
          {/each}
        </div>
      </section>
    {/if}

    {#if colors.length}
      <section class="colors">
        <h3>Couleurs</h3>
        <div class="row">
          {#each colors as c (c.id)}
            <div class="color">
              <button aria-label={c.label} aria-expanded={open === c.id} onclick={() => (open = open === c.id ? null : c.id)}>
                <span class="chip" class:none={style[c.id] === null} style:background={style[c.id]}></span>
              </button>
              <span>{c.label}</span>
            </div>
          {/each}
        </div>
        {#if open}
          {@const field = colors.find((c) => c.id === open)}
          {#if field}
            <div class="popover">
              <Swatches value={style[field.id]} nullable={field.nullable} pick={(color) => { setStyle({ [field.id]: color }); open = null; }} />
            </div>
          {/if}
        {/if}
      </section>
    {/if}

    {#if has("font")}
      <section>
        <h3>Texte</h3>
        <div class="font">
          <select aria-label="Police" value={style.font} onchange={(e) => setStyle({ font: e.currentTarget.value as Style["font"] })}>
            {#each FONTS as f (f.id)}<option value={f.id}>{f.label}</option>{/each}
          </select>
          <input type="number" aria-label="Taille du texte" min="8" max="200" value={Math.round(style.fontSize)} onchange={(e) => setStyle({ fontSize: Math.min(200, Math.max(8, e.currentTarget.valueAsNumber || style.fontSize)) })} />
          <button class="toggle bold" class:active={style.bold} aria-pressed={style.bold} aria-label="Gras" onclick={() => setStyle({ bold: !style.bold })}>B</button>
          <button class="toggle italic" class:active={style.italic} aria-pressed={style.italic} aria-label="Italique" onclick={() => setStyle({ italic: !style.italic })}>I</button>
        </div>
      </section>
    {/if}

    {#if has("lens")}
      <section class="sliders shadow">
        <h3>Forme</h3>
        <div class="segments">
          {#each [["rect", "Rectangle"], ["ellipse", "Rond"]] as const as [shape, label] (shape)}
            <button class:active={extras.lens === shape} aria-pressed={extras.lens === shape} onclick={() => setExtra({ lens: shape })}>{label}</button>
          {/each}
        </div>
      </section>
    {/if}

    {#if has("size") || has("strokeWidth") || has("radius") || has("block") || has("dim") || has("magnification")}
      <section class="sliders">
        {#if has("size")}
          <Slider label="Taille" min={12} max={200} value={style.fontSize} text="{Math.round(style.fontSize)} px" set={(v, live) => setStyle({ fontSize: v }, live)} />
        {/if}
        {#if has("magnification")}
          <Slider label="Grossissement" min={1.25} max={5} step={0.25} value={extras.magnification} text="× {extras.magnification}" set={(v, live) => setExtra({ magnification: v }, live)} />
        {/if}
        {#if has("block")}
          <Slider label="Intensité" min={8} max={64} step={2} value={extras.block} text="{extras.block} px" set={(v, live) => setExtra({ block: v }, live)} />
        {/if}
        {#if has("dim")}
          <Slider label="Assombrir" min={0.2} max={0.85} step={0.05} value={extras.dim} text="{Math.round(extras.dim * 100)} %" set={(v, live) => setExtra({ dim: v }, live)} />
        {/if}
        {#if has("strokeWidth")}
          <Slider label={kind === "highlighter" || kind === "pen" ? "Épaisseur" : "Contour"} max={kind === "highlighter" ? 80 : 32} value={style.strokeWidth} text="{Math.round(style.strokeWidth)} px" set={(v, live) => setStyle({ strokeWidth: v }, live)} />
        {/if}
        {#if has("radius")}
          <Slider label="Coins arrondis" max={80} value={style.radius} text="{Math.round(style.radius)} px" set={(v, live) => setStyle({ radius: v }, live)} />
        {/if}
      </section>
    {/if}

    {#if has("shadow")}
      <section class="sliders shadow">
        <div class="heading">
          <h3>Ombre portée</h3>
          <button class="switch" role="switch" aria-checked={style.shadow !== null} aria-label="Ombre portée" onclick={() => setStyle({ shadow: style.shadow ? null : { ...SOFT } })}></button>
        </div>
        {#if style.shadow}
          <div class="segments">
            {#each SHADOWS as preset (preset.label)}
              {@const on = preset.shadow.blur === style.shadow.blur && preset.shadow.distance === style.shadow.distance && preset.shadow.opacity === style.shadow.opacity}
              <button class:active={on} aria-pressed={on} onclick={() => setStyle({ shadow: { ...preset.shadow } })}>{preset.label}</button>
            {/each}
          </div>
          <Slider label="Flou" max={48} value={style.shadow.blur} text="{style.shadow.blur} px" set={(v, live) => shadow({ blur: v }, live)} />
          <Slider label="Distance" max={40} value={style.shadow.distance} text="{style.shadow.distance} px" set={(v, live) => shadow({ distance: v }, live)} />
          <Slider label="Opacité" max={100} value={Math.round(style.shadow.opacity * 100)} text="{Math.round(style.shadow.opacity * 100)} %" set={(v, live) => shadow({ opacity: v / 100 }, live)} />
        {/if}
      </section>
    {/if}

    {#if kind === "crop"}
      <p>Trace la zone à garder. L'image d'origine est conservée.</p>
      <button class="wide" disabled={!cropped} onclick={uncrop}>Image entière</button>
    {:else if !fields.length}
      <p>{count ? "Ces objets n'ont aucun réglage commun." : "Choisis un outil, ou clique un objet pour régler son apparence."}</p>
    {/if}
  </div>

  <div class="layers">
    {#if layers}
      <ul aria-label="Calques">
        {#each [...items].reverse() as item (item.id)}
          <li class:active={selected.includes(item.id)}>
            <button class="layer" onclick={(e) => pickLayer(item.id, e.shiftKey)}><Icon name={toolOf(item)} size={16} /><span>{describe(item)}</span></button>
            <button class="small" aria-label="Monter" title="Monter" disabled={item === items.at(-1)} onclick={() => shiftLayer(item.id, 1)}><Icon name="up" size={14} /></button>
            <button class="small" aria-label="Descendre" title="Descendre" disabled={item === items[0]} onclick={() => shiftLayer(item.id, -1)}><Icon name="chevron" size={14} /></button>
          </li>
        {/each}
      </ul>
    {/if}
    <button class="wide spread" aria-expanded={layers} disabled={!items.length} onclick={() => (layers = !layers)}>
      <span>Calques · {items.length}</span><Icon name={layers ? "chevron" : "up"} size={16} />
    </button>
  </div>
</aside>

<style>
  aside {
    display: flex;
    flex-direction: column;
    flex: none;
    gap: 14px;
    box-sizing: border-box;
    width: 300px;
    min-height: 0;
    padding: 16px 18px;
    border-left: 1px solid rgb(var(--ink) / 6%);
    background: var(--panel);
  }
  header {
    display: flex;
    align-items: center;
    gap: 10px;
  }
  .kind {
    display: flex;
    color: var(--accent-text);
  }
  h2 {
    flex: 1;
    margin: 0;
    font-size: 16px;
    font-weight: 700;
  }
  h3 {
    margin: 0 0 9px;
    color: var(--muted);
    font-size: 11px;
    font-weight: 600;
    letter-spacing: 0.06em;
    text-transform: uppercase;
  }
  p {
    margin: 0;
    color: var(--muted);
    line-height: 1.5;
  }
  .body {
    display: flex;
    flex: 1;
    flex-direction: column;
    gap: 17px;
    min-height: 0;
    overflow: hidden auto;
    margin: 0 -4px;
    padding: 2px 4px;
  }
  section {
    flex: none;
  }
  button {
    display: flex;
    align-items: center;
    justify-content: center;
    padding: 0;
    border: 0;
    background: transparent;
    color: inherit;
    font: inherit;
    cursor: pointer;
  }
  button:disabled {
    opacity: 0.35;
    cursor: default;
  }
  .small {
    width: 30px;
    height: 30px;
    border-radius: 8px;
    color: var(--muted);
  }
  .small:hover:enabled {
    background: var(--control);
  }
  .danger {
    color: var(--danger);
  }
  .variants {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }
  .variants.grid {
    display: grid;
    grid-template-columns: repeat(5, 1fr);
  }
  .variants button {
    flex: 1 0 36px;
    height: 40px;
    border: 1.5px solid transparent;
    border-radius: 10px;
    background: var(--control);
    color: var(--soft);
  }
  .variants button.active {
    border-color: #3d8fe6;
    background: rgb(10 108 214 / 28%);
    color: var(--strong);
  }
  .stamps {
    display: grid;
    grid-template-columns: repeat(6, 1fr);
    gap: 6px;
  }
  .stamps button {
    height: 36px;
    border: 1.5px solid transparent;
    border-radius: 9px;
    background: var(--control);
    font-size: 18px;
  }
  .stamps button.active {
    border-color: #3d8fe6;
    background: rgb(10 108 214 / 28%);
  }
  .colors {
    position: relative;
  }
  .row {
    display: flex;
    gap: 10px;
  }
  .color {
    display: flex;
    flex: 1;
    flex-direction: column;
    align-items: center;
    gap: 6px;
    color: var(--muted);
    font-size: 12px;
  }
  .color button {
    width: 100%;
    height: 36px;
    border: 1px solid rgb(var(--ink) / 10%);
    border-radius: 10px;
    background: var(--control);
  }
  .color button[aria-expanded="true"] {
    border-color: #3d8fe6;
  }
  .chip {
    width: 22px;
    height: 22px;
    border-radius: 6px;
    box-shadow: inset 0 0 0 1px rgb(128 128 128 / 50%);
  }
  .chip.none {
    background: linear-gradient(135deg, transparent 45%, #ff6b6b 45% 55%, transparent 55%);
  }
  .popover {
    display: flex;
    justify-content: center;
    margin-top: 8px;
  }
  .font {
    display: flex;
    gap: 6px;
  }
  select,
  input[type="number"] {
    height: 32px;
    border: 0;
    border-radius: 8px;
    background: var(--control);
    color: var(--text);
    font: inherit;
    font-weight: 500;
  }
  select {
    flex: 1;
    min-width: 0;
    padding: 0 8px;
  }
  input[type="number"] {
    width: 52px;
    text-align: center;
    font-weight: 600;
  }
  .toggle {
    width: 34px;
    height: 32px;
    border-radius: 8px;
    background: var(--control);
    color: var(--soft);
    font-size: 14px;
  }
  .toggle.active {
    background: var(--track);
    color: var(--strong);
  }
  .bold {
    font-weight: 800;
  }
  .italic {
    font-style: italic;
  }
  .sliders {
    display: flex;
    flex-direction: column;
    gap: 12px;
  }
  .shadow {
    padding-top: 16px;
    border-top: 1px solid rgb(var(--ink) / 8%);
  }
  .heading {
    display: flex;
    align-items: center;
    justify-content: space-between;
  }
  .heading h3 {
    margin: 0;
  }
  .switch {
    position: relative;
    width: 38px;
    height: 22px;
    border-radius: 999px;
    background: var(--track);
  }
  .switch::after {
    position: absolute;
    top: 2px;
    left: 2px;
    width: 18px;
    height: 18px;
    border-radius: 50%;
    background: #fff;
    content: "";
  }
  .switch[aria-checked="true"] {
    background: #0a6cd6;
  }
  .switch[aria-checked="true"]::after {
    left: 18px;
  }
  .segments {
    display: flex;
    gap: 2px;
    padding: 3px;
    border-radius: 10px;
    background: var(--control);
  }
  .segments button {
    flex: 1;
    height: 30px;
    border-radius: 7px;
    color: var(--soft);
    font-weight: 500;
  }
  .segments button.active {
    background: var(--track);
    color: var(--strong);
  }
  .wide {
    flex: none;
    width: 100%;
    height: 38px;
    border-radius: 10px;
    background: var(--control);
    font-size: 14px;
    font-weight: 500;
  }
  .spread {
    justify-content: space-between;
    box-sizing: border-box;
    padding: 0 12px;
  }
  .layers {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
  ul {
    max-height: 180px;
    margin: 0;
    padding: 0;
    overflow-y: auto;
    list-style: none;
  }
  li {
    display: flex;
    border-radius: 8px;
  }
  li.active {
    background: rgb(10 108 214 / 28%);
  }
  li .small {
    width: 26px;
  }
  .layer {
    flex: 1;
    justify-content: flex-start;
    gap: 8px;
    min-width: 0;
    height: 30px;
    padding: 0 8px;
  }
  .layer span {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
</style>
