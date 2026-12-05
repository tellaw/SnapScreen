<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { onMount } from "svelte";
  import { bindingFrom, shortcutText, type Binding, type Mode, type Shortcuts } from "../lib/shortcuts";

  type Preferences = {
    settings: { shortcuts: Shortcuts; checkUpdates: boolean };
    welcome: boolean;
    failures: { mode: Mode; message: string }[];
    autostart: boolean | null;
    screenAllowed: boolean;
    accessibilityAllowed: boolean;
    version: string;
    development: boolean;
  };

  const ACTIONS: { mode: Mode; label: string }[] = [
    { mode: "region", label: "Capturer une zone" },
    { mode: "window", label: "Capturer une fenêtre" },
    { mode: "screen", label: "Capturer l'écran" },
    { mode: "scroll", label: "Capturer avec défilement" },
    { mode: "repeat", label: "Répéter la dernière capture" },
  ];

  let prefs = $state<Preferences | null>(null);
  let recording = $state<Mode | null>(null);
  let refused = $state<{ mode: Mode; message: string } | null>(null);
  let error = $state("");

  async function run(command: string, args?: Record<string, unknown>) {
    error = "";
    try {
      const next = await invoke<Preferences | null>(command, args);
      if (next) prefs = next;
    } catch (e) {
      error = String(e);
    }
  }

  const refresh = () => invoke<Preferences>("get_preferences").then((p) => (prefs = p), (e) => (error = String(e)));

  function record(mode: Mode) {
    refused = null;
    recording = mode;
    // Libérés pendant la saisie : taper un raccourci actif ne doit pas capturer.
    void run("record_shortcut", { active: true });
  }

  function cancel() {
    if (!recording) return;
    recording = null;
    void run("record_shortcut", { active: false }).then(refresh);
  }

  async function assign(mode: Mode, binding: Binding) {
    recording = null;
    try {
      prefs = await invoke<Preferences>("set_shortcut", { mode, binding });
      refused = null;
    } catch (e) {
      refused = { mode, message: String(e) };
      await refresh();
    }
  }

  function key(e: KeyboardEvent) {
    if (!recording) {
      if (e.key === "Escape" || (e.metaKey && e.key.toLowerCase() === "w")) {
        e.preventDefault();
        void run("close_preferences");
      }
      return;
    }
    e.preventDefault();
    e.stopPropagation();
    const bare = !e.ctrlKey && !e.altKey && !e.metaKey && !e.shiftKey;
    if (bare && e.key === "Escape") return cancel();
    if (bare && (e.key === "Backspace" || e.key === "Delete")) return void assign(recording, { keys: "", key: "" });
    const binding = bindingFrom(e);
    if (binding) void assign(recording, binding);
  }

  const problem = (mode: Mode) => (refused?.mode === mode ? refused.message : prefs?.failures.find((f) => f.mode === mode)?.message);

  onMount(() => {
    void refresh();
    // Les autorisations se donnent ailleurs : la page suit leur état.
    const timer = setInterval(() => {
      if (!recording) void refresh();
    }, 1500);
    return () => clearInterval(timer);
  });
</script>

<svelte:window onkeydowncapture={key} onblur={cancel} />

{#snippet permission(id: "screen" | "accessibility", label: string, why: string, allowed: boolean)}
  <div class="row">
    <div class="what">
      <span>{label}</span>
      <small>{why}</small>
    </div>
    {#if allowed}
      <span class="granted">✓ Autorisé</span>
    {:else}
      <button class="primary" onclick={() => run("allow", { permission: id })}>Autoriser…</button>
    {/if}
  </div>
{/snippet}

{#if prefs}
  <main>
    <header>
      <svg width="48" height="48" viewBox="0 0 32 32" aria-hidden="true">
        <defs><linearGradient id="logo" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#3b97ff" /><stop offset="1" stop-color="#0a56c8" /></linearGradient></defs>
        <rect width="32" height="32" rx="9" fill="url(#logo)" />
        <path d="M9 13V11a2 2 0 0 1 2-2h2M19 9h2a2 2 0 0 1 2 2v2M23 19v2a2 2 0 0 1-2 2h-2M13 23h-2a2 2 0 0 1-2-2v-2" fill="none" stroke="#fff" stroke-width="2" stroke-linecap="round" />
        <circle cx="16" cy="16" r="2.6" fill="#fff" />
      </svg>
      <div>
        <h1>{prefs.welcome ? "Bienvenue dans SnapScreen" : "Réglages"}</h1>
        <p>
          {prefs.welcome
            ? "SnapScreen reste dans la barre des menus, en haut de l'écran. Donnez-lui les autorisations ci-dessous pour commencer."
            : `SnapScreen ${prefs.version}${prefs.development ? " · développement" : ""}`}
        </p>
      </div>
    </header>

    <section aria-labelledby="permissions">
      <h2 id="permissions">Autorisations</h2>
      {@render permission("screen", "Enregistrement de l'écran", "Indispensable pour capturer. Prend effet après un redémarrage de SnapScreen.", prefs.screenAllowed)}
      {#if !prefs.screenAllowed}
        <div class="row">
          <small>Autorisation donnée dans les Réglages Système ?</small>
          <button onclick={() => run("restart_app")}>Relancer SnapScreen</button>
        </div>
      {/if}
      {@render permission("accessibility", "Accessibilité", "Seulement pour la capture avec défilement.", prefs.accessibilityAllowed)}
    </section>

    <section aria-labelledby="shortcuts">
      <h2 id="shortcuts">Raccourcis</h2>
      {#each ACTIONS as action (action.mode)}
        <div class="row">
          <div class="what">
            <span>{action.label}</span>
            {#if problem(action.mode)}<small class="problem" role="alert">{problem(action.mode)}</small>{/if}
          </div>
          <button class="shortcut" class:recording={recording === action.mode} aria-label="Raccourci : {action.label}"
            onclick={() => (recording === action.mode ? cancel() : record(action.mode))}>
            {recording === action.mode ? "Tapez le raccourci…" : shortcutText(prefs.settings.shortcuts[action.mode]) || "Aucun"}
          </button>
        </div>
      {/each}
      <div class="row">
        <small>Échap annule la saisie, ⌫ retire le raccourci.</small>
        <button onclick={() => { refused = null; void run("reset_shortcuts"); }}>Rétablir ⌃⇧1 à ⌃⇧5</button>
      </div>
    </section>

    <section aria-labelledby="general">
      <h2 id="general">Général</h2>
      <label class="row">
        <div class="what">
          <span>Lancer à l'ouverture de session</span>
          {#if prefs.autostart === null}<small>Disponible dans l'application installée.</small>{/if}
        </div>
        <input type="checkbox" checked={prefs.autostart ?? false} disabled={prefs.autostart === null}
          onchange={(e) => run("set_autostart", { enabled: e.currentTarget.checked }).then(refresh)} />
      </label>
      <label class="row">
        <div class="what">
          <span>Rechercher les mises à jour au lancement</span>
          <small>La seule connexion de SnapScreen à Internet.</small>
        </div>
        <input type="checkbox" checked={prefs.settings.checkUpdates} onchange={(e) => run("set_check_updates", { enabled: e.currentTarget.checked })} />
      </label>
      <div class="row">
        <small>Version {prefs.version}</small>
        <button onclick={() => run("check_updates_now")}>Rechercher maintenant</button>
      </div>
    </section>

    {#if error}<p class="problem" role="alert">{error}</p>{/if}

    <footer>
      <button class="primary" onclick={() => run("close_preferences")}>{prefs.welcome ? "Commencer" : "Fermer"}</button>
    </footer>
  </main>
{:else if error}
  <p class="problem" role="alert">{error}</p>
{/if}

<style>
  :global(:root) {
    color-scheme: light dark;
    font: 13px system-ui, sans-serif;
  }
  :global(body) {
    margin: 0;
    background: Canvas;
    color: CanvasText;
    user-select: none;
  }
  main {
    display: flex;
    flex-direction: column;
    gap: 18px;
    padding: 20px 24px;
  }
  header {
    display: flex;
    align-items: center;
    gap: 14px;
  }
  header svg {
    flex: none;
  }
  h1 {
    margin: 0;
    font-size: 19px;
  }
  header p {
    margin: 3px 0 0;
    opacity: 0.7;
  }
  h2 {
    margin: 0 0 6px;
    font-size: 12px;
    text-transform: uppercase;
    letter-spacing: 0.04em;
    opacity: 0.6;
  }
  section {
    display: flex;
    flex-direction: column;
  }
  .row {
    display: flex;
    justify-content: space-between;
    align-items: center;
    gap: 16px;
    min-height: 30px;
    padding: 6px 0;
    border-top: 1px solid color-mix(in srgb, CanvasText 12%, transparent);
  }
  .what {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }
  small {
    opacity: 0.65;
  }
  .granted {
    color: light-dark(#1a7f37, #3fb950);
    white-space: nowrap;
  }
  .problem {
    color: light-dark(#c4262e, #ff6b6b);
    opacity: 1;
  }
  button {
    padding: 5px 12px;
    border: 1px solid color-mix(in srgb, CanvasText 20%, transparent);
    border-radius: 6px;
    background: ButtonFace;
    color: ButtonText;
    font: inherit;
    white-space: nowrap;
  }
  button.primary {
    border-color: transparent;
    background: #0a84ff;
    color: white;
  }
  .shortcut {
    min-width: 150px;
    font-size: 14px;
    letter-spacing: 0.05em;
  }
  .shortcut.recording {
    border-color: #0a84ff;
    box-shadow: 0 0 0 2px color-mix(in srgb, #0a84ff 40%, transparent);
    font-size: 13px;
    letter-spacing: normal;
  }
  footer {
    display: flex;
    justify-content: flex-end;
  }
</style>
