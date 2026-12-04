<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { onMount } from "svelte";
  import { shortcutText, type Shortcuts } from "../lib/shortcuts";

  export type Choice = "region" | "window" | "screen" | "scroll";
  type Settings = { delaySeconds: number; openEditor: boolean; copy: boolean; shortcuts: Shortcuts };

  let { mode, choose }: { mode: "region" | "window" | "scroll"; choose: (choice: Choice) => void } = $props();

  const MODES: { id: Choice; label: string; key: string; icon: string }[] = [
    { id: "region", label: "Zone", key: "1", icon: "M4 9V5a1 1 0 0 1 1-1h4M15 4h4a1 1 0 0 1 1 1v4M20 15v4a1 1 0 0 1-1 1h-4M9 20H5a1 1 0 0 1-1-1v-4" },
    { id: "window", label: "Fenêtre", key: "2", icon: "M5 5h14a2 2 0 0 1 2 2v10a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V7a2 2 0 0 1 2-2zM3 9.5h18M6.5 7.2h.01M9 7.2h.01" },
    { id: "screen", label: "Écran", key: "3", icon: "M5 4h14a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V6a2 2 0 0 1 2-2zM8 20h8M12 16v4" },
    { id: "scroll", label: "Défilement", key: "4", icon: "M5 10V5a2 2 0 0 1 2-2h10a2 2 0 0 1 2 2v5M12 8v13M8 17l4 4 4-4" },
  ];
  const DELAYS = [0, 3, 5, 10];

  let settings = $state<Settings | null>(null);
  let error = $state("");
  let saving: Promise<unknown> = Promise.resolve();

  function change(next: Partial<Settings>) {
    if (!settings) return;
    settings = { ...settings, ...next };
    const value = $state.snapshot(settings);
    saving = saving.then(() => invoke("set_settings", { settings: value })).catch((e) => (error = String(e)));
  }

  // Une autre durée, enregistrée auparavant, reste visible et sélectionnée.
  const delays = $derived([...new Set([...DELAYS, settings?.delaySeconds ?? 0])].sort((a, b) => a - b));

  /** À attendre avant de capturer : le cœur lit les réglages enregistrés. */
  export const saved = () => saving;

  onMount(() => {
    invoke<Settings>("get_settings").then(
      (s) => (settings = s),
      (e) => (error = String(e)),
    );
  });

  /** Les gestes sur la barre ne doivent pas tracer de sélection. */
  const keep = (e: Event) => e.stopPropagation();
</script>

{#snippet icon(path: string, size: number)}
  <svg width={size} height={size} viewBox="0 0 24 24" aria-hidden="true"><path d={path} /></svg>
{/snippet}

{#if settings}
  <div class="bar" role="toolbar" aria-label="Capture" tabindex="-1" onpointerdown={keep} onpointermove={keep} onpointerup={keep}>
    <svg class="logo" width="46" height="46" viewBox="0 0 32 32" role="img" aria-label="SnapScreen">
      <defs><linearGradient id="logo" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#3b97ff" /><stop offset="1" stop-color="#0a56c8" /></linearGradient></defs>
      <rect width="32" height="32" rx="9" fill="url(#logo)" />
      <path d="M9 13V11a2 2 0 0 1 2-2h2M19 9h2a2 2 0 0 1 2 2v2M23 19v2a2 2 0 0 1-2 2h-2M13 23h-2a2 2 0 0 1-2-2v-2" fill="none" stroke="#fff" stroke-width="2" stroke-linecap="round" />
      <circle cx="16" cy="16" r="2.6" fill="#fff" />
    </svg>
    <span class="separator"></span>

    <div class="modes">
      {#each MODES as m (m.id)}
        <button class="mode" class:active={mode === m.id} aria-pressed={mode === m.id} title="{m.label} (touche {m.key})" onclick={() => choose(m.id)}>
          {@render icon(m.icon, 19)}
          {m.label}
          {#if settings.shortcuts[m.id].keys}<span class="shortcut">{shortcutText(settings.shortcuts[m.id])}</span>{/if}
        </button>
      {/each}
    </div>
    <span class="separator"></span>

    <div class="delay" role="group" aria-label="Délai avant la capture">
      {@render icon("M4 13a8 8 0 1 0 16 0a8 8 0 1 0-16 0M12 9v4l2.5 2M9.5 2.5h5", 17)}
      Délai
      <div class="segments">
        {#each delays as seconds (seconds)}
          <button class:active={settings.delaySeconds === seconds} aria-pressed={settings.delaySeconds === seconds} onclick={() => change({ delaySeconds: seconds })}>
            {seconds ? `${seconds} s` : "Aucun"}
          </button>
        {/each}
      </div>
    </div>
    <span class="separator"></span>

    <div class="checks">
      <label title="Ouvrir l'éditeur après la capture">
        <input type="checkbox" checked={settings.openEditor} onchange={(e) => change({ openEditor: e.currentTarget.checked })} />
        Éditeur
      </label>
      <label title="Copier l'image dans le presse-papiers">
        <input type="checkbox" checked={settings.copy} onchange={(e) => change({ copy: e.currentTarget.checked })} />
        Copier
      </label>
    </div>
    <button class="close" aria-label="Annuler la capture" title="Annuler (Échap)" onclick={() => invoke("cancel_selection")}>
      {@render icon("M6 6l12 12M18 6L6 18", 18)}
    </button>
    {#if error}<p role="alert">{error}</p>{/if}
  </div>
{/if}

<style>
  /* Variante « E · Clair compact + raccourcis » de la maquette. */
  .bar {
    position: absolute;
    top: 40px;
    left: 50%;
    display: flex;
    align-items: center;
    gap: 14px;
    padding: 8px 12px;
    transform: translateX(-50%);
    border: 1px solid rgb(0 0 0 / 8%);
    border-radius: 16px;
    background: rgb(250 250 252 / 94%);
    box-shadow: 0 12px 36px rgb(20 30 50 / 28%);
    color: #1d1d22;
    color-scheme: light;
    font-family: -apple-system, BlinkMacSystemFont, "SF Pro Text", Inter, system-ui, sans-serif;
    -webkit-font-smoothing: antialiased;
    white-space: nowrap;
    cursor: default;
  }
  svg {
    flex: none;
    fill: none;
    stroke: currentColor;
    stroke-width: 1.8;
    stroke-linecap: round;
    stroke-linejoin: round;
  }
  .logo {
    stroke: none;
  }
  .separator {
    flex: none;
    width: 1px;
    height: 26px;
    background: rgb(0 0 0 / 14%);
  }
  button {
    display: flex;
    align-items: center;
    justify-content: center;
    border: 0;
    background: transparent;
    color: inherit;
    font: inherit;
    cursor: pointer;
  }
  button:focus-visible {
    outline: 2px solid #0a6cd6;
    outline-offset: 1px;
  }
  .modes {
    display: flex;
    gap: 2px;
  }
  .mode {
    gap: 8px;
    height: 40px;
    padding: 0 12px 0 14px;
    border-radius: 9px;
    color: #2a2a30;
    font-size: 14px;
    font-weight: 600;
  }
  .mode:hover {
    background: rgb(0 0 0 / 6%);
  }
  .mode.active {
    background: #0a6cd6;
    color: #fff;
  }
  .shortcut {
    color: #6b6b73;
    font-size: 11px;
    font-weight: 500;
  }
  .active .shortcut {
    color: rgb(255 255 255 / 85%);
  }
  /* Écran étroit : les raccourcis restent dans l'infobulle de chaque mode. */
  @media (max-width: 1300px) {
    .shortcut {
      display: none;
    }
    .mode {
      padding: 0 12px;
    }
  }
  .delay {
    display: flex;
    align-items: center;
    gap: 8px;
    color: #55555d;
    font-size: 13px;
  }
  .segments {
    display: flex;
    gap: 2px;
    padding: 3px;
    border-radius: 10px;
    background: rgb(0 0 0 / 7%);
  }
  .segments button {
    height: 32px;
    padding: 0 11px;
    border-radius: 7px;
    color: #1d1d22;
    font-size: 13px;
    font-weight: 500;
  }
  .segments button.active {
    background: #fff;
    box-shadow: 0 1px 3px rgb(0 0 0 / 18%);
  }
  .checks {
    display: flex;
    gap: 16px;
  }
  label {
    display: flex;
    align-items: center;
    gap: 7px;
    font-size: 14px;
    font-weight: 500;
    cursor: pointer;
  }
  input {
    width: 16px;
    height: 16px;
    margin: 0;
    accent-color: #0a6cd6;
  }
  .close {
    width: 32px;
    height: 32px;
    padding: 0;
    border-radius: 50%;
    color: #6b6b73;
  }
  .close:hover {
    background: rgb(0 0 0 / 7%);
  }
  p {
    position: absolute;
    top: calc(100% + 6px);
    left: 0;
    margin: 0;
    padding: 4px 10px;
    border-radius: 6px;
    background: #7a1f22;
    color: #fff;
    font-size: 11px;
  }
</style>
