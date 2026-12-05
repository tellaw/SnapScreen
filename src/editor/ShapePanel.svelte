<script lang="ts">
  import Icon from "./Icon.svelte";
  import { GROUPS, KEYS, LABELS, type Tool } from "./tools";

  let { tool, pick }: { tool: Tool; pick: (tool: Tool) => void } = $props();
  const listed = $derived(GROUPS.some((g) => g.tools.includes(tool)));
</script>

<div class="panel" role="dialog" aria-label="Bibliothèque de formes">
  {#each GROUPS as group (group.title)}
    <section>
      <h2>{group.title}</h2>
      <div class="grid">
        {#each group.tools as t (t)}
          <button class:active={tool === t} aria-pressed={tool === t} aria-label={LABELS[t]} title="{LABELS[t]}{KEYS[t] ? ` (${KEYS[t]})` : ''}" onclick={() => pick(t)}>
            <Icon name={t} size={26} />
          </button>
        {/each}
      </div>
    </section>
  {/each}
  <footer>
    <strong>{listed ? LABELS[tool] : "Choisis une forme"}</strong>
    <span>{listed ? (KEYS[tool] ?? "") : "F"}</span>
  </footer>
</div>

<style>
  .panel {
    position: absolute;
    top: 12px;
    left: 12px;
    z-index: 3;
    display: flex;
    flex-direction: column;
    gap: 14px;
    box-sizing: border-box;
    width: 292px;
    max-height: calc(100% - 24px);
    padding: 16px;
    overflow-y: auto;
    border: 1px solid rgb(var(--ink) / 12%);
    border-radius: 18px;
    background: var(--popup);
    box-shadow: 0 14px 44px var(--shadow);
    cursor: default;
  }
  h2 {
    margin: 0 0 8px;
    color: var(--muted);
    font-size: 11px;
    font-weight: 600;
    letter-spacing: 0.06em;
    text-transform: uppercase;
  }
  .grid {
    display: grid;
    grid-template-columns: repeat(4, minmax(0, 1fr));
    gap: 8px;
  }
  button {
    display: flex;
    align-items: center;
    justify-content: center;
    height: 52px;
    padding: 0;
    border: 0;
    border-radius: 11px;
    background: var(--control);
    color: var(--soft);
    cursor: pointer;
  }
  button:hover {
    background: var(--control-hover);
  }
  button.active {
    background: #0a6cd6;
    color: #fff;
  }
  footer {
    display: flex;
    justify-content: space-between;
    padding-top: 12px;
    border-top: 1px solid rgb(var(--ink) / 8%);
    font-size: 13px;
  }
  footer span {
    color: var(--muted);
  }
</style>
