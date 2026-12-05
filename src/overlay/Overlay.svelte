<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { getCurrentWebviewWindow } from "@tauri-apps/api/webviewWindow";
  import { onMount } from "svelte";
  import Bar, { type Choice } from "./Bar.svelte";
  import Loupe from "./Loupe.svelte";
  import { arrowStep, clampPoint, rectFrom, targetAt, type Point, type Rect } from "./geometry";

  interface FrameInfo {
    session: number;
    width: number;
    height: number;
    mode: Mode;
    bar: boolean;
    targets: Target[];
  }
  type Mode = "region" | "window" | "screen" | "scroll";
  type Target = Rect & { id: number; app: string };

  const monitor = Number(new URLSearchParams(location.search).get("monitor") ?? 0);

  let canvas = $state<HTMLCanvasElement>(undefined!);
  let frame = $state.raw<FrameInfo | null>(null);
  let mode = $state<Mode>("region");
  let bar = $state<ReturnType<typeof Bar>>();
  let dragging = $state(false);
  /** Fenêtre survolée, située en pixels CSS. */
  let hovered = $state.raw<(Target & { box: Rect }) | null>(null);
  /** En mode écran : le pointeur est sur celui-ci. */
  let over = $state(false);
  /** Une zone se trace, au pixel près ; une fenêtre ou un écran se désignent. */
  const tracing = $derived(mode === "region" || mode === "scroll");
  /** Départ du tracé, en pixels de l'image. */
  let start: Point | null = null;
  let selection = $state<Rect | null>(null);
  let pixels = $state<Rect | null>(null);
  /** Point visé, en pixels de l'image : le pointeur, ajusté aux flèches. */
  let cursor = $state.raw<Point | null>(null);
  let mouse: Point = { x: 0, y: 0 };
  let offset: Point = { x: 0, y: 0 };
  /** Place du pointeur au dernier ajustement : s'en écarter l'abandonne. */
  let nudgedAt: Point | null = null;
  /** En mode défilement, un clic désigne une fenêtre et un tracé une zone. */
  const drawn = $derived(!!selection && (selection.width >= 4 || selection.height >= 4));
  const windows = $derived(mode === "window" || (mode === "scroll" && !drawn));
  const SCROLL_HINT = "elle défilera seule · Échap pour annuler";

  const nextPaint = () =>
    new Promise<void>((done) => requestAnimationFrame(() => requestAnimationFrame(() => done())));

  async function load(info: FrameInfo) {
    const t0 = performance.now();
    const buffer = await invoke<ArrayBuffer>("frame_pixels", { session: info.session, monitor });
    const t1 = performance.now();
    canvas.width = info.width;
    canvas.height = info.height;
    const image = new ImageData(new Uint8ClampedArray(buffer), info.width, info.height);
    canvas.getContext("2d")!.putImageData(image, 0, 0);
    const t2 = performance.now();
    frame = info;
    mode = info.mode;
    dragging = false;
    selection = pixels = start = null;
    hovered = null;
    over = false;
    forget();

    // L'image est dessinée avant que la fenêtre soit affichée : pas d'ancienne capture visible.
    await invoke("overlay_drawn", { session: info.session, monitor });
    await nextPaint();
    await invoke("overlay_painted", {
      session: info.session,
      monitor,
      transferMs: t1 - t0,
      drawMs: t2 - t1,
    });
  }

  /** Rend la mémoire de l'image tant que la fenêtre reste masquée. */
  function releaseFrame() {
    canvas.width = canvas.height = 0;
    frame = null;
    selection = pixels = start = null;
    hovered = null;
    over = false;
    forget();
  }

  function forget() {
    cursor = nudgedAt = null;
    offset = { x: 0, y: 0 };
  }

  const scale = () => ({ x: frame!.width / innerWidth, y: frame!.height / innerHeight });

  function locate(event: PointerEvent) {
    if (!frame) return;
    mouse = { x: event.clientX, y: event.clientY };
    // Pendant le tracé l'ajustement tient, malgré un tremblement au relâchement.
    if (!start && nudgedAt && Math.hypot(mouse.x - nudgedAt.x, mouse.y - nudgedAt.y) > 6) {
      offset = { x: 0, y: 0 };
      nudgedAt = null;
    }
    const s = scale();
    cursor = clampPoint({ x: mouse.x * s.x + offset.x, y: mouse.y * s.y + offset.y }, frame.width, frame.height);
  }

  function nudge(by: Point) {
    if (!frame || !cursor) return;
    const next = clampPoint({ x: cursor.x + by.x, y: cursor.y + by.y }, frame.width, frame.height);
    offset = { x: offset.x + next.x - cursor.x, y: offset.y + next.y - cursor.y };
    nudgedAt = mouse;
    cursor = next;
    stretch();
  }

  /** Étend la sélection en cours jusqu'au point visé. */
  function stretch() {
    if (!start || !cursor) return;
    const s = scale();
    pixels = rectFrom(start, cursor);
    selection = { x: pixels.x / s.x, y: pixels.y / s.y, width: pixels.width / s.x, height: pixels.height / s.y };
  }

  function point(event: PointerEvent) {
    if (!frame) return;
    const sx = frame.width / innerWidth;
    const sy = frame.height / innerHeight;
    const t = targetAt(frame.targets, { x: event.clientX * sx, y: event.clientY * sy });
    hovered = t && { ...t, box: { x: t.x / sx, y: t.y / sy, width: t.width / sx, height: t.height / sy } };
  }

  async function pick(event: PointerEvent) {
    if (event.button !== 0) return;
    point(event);
    if (hovered) await complete("finish_window", { window: hovered.id });
  }

  function update(event: PointerEvent) {
    locate(event);
    stretch();
  }

  async function finish(event: PointerEvent) {
    if (!start) return;
    update(event);
    start = null;
    dragging = false;
    if (!frame || !pixels || pixels.width < 2 || pixels.height < 2) {
      selection = pixels = null;
      return;
    }
    await complete("finish_selection", { rect: pixels });
  }

  /** Les réglages de la barre sont enregistrés avant que le cœur ne les lise. */
  async function complete(command: string, args: Record<string, unknown> = {}) {
    if (!frame) return;
    const { session } = frame;
    await bar?.saved();
    await invoke(command, { session, monitor, ...args });
  }

  function choose(choice: Choice) {
    void invoke("set_mode", { mode: choice });
  }

  $effect(() => {
    if (mode !== "screen" || !frame) return;
    const { session } = frame;
    let stopped = false;
    let timer: ReturnType<typeof setTimeout>;
    const follow = async () => {
      // Un échec signifie que la capture est terminée : le suivi s'arrête.
      const found = await invoke<boolean>("pointer_over", { session, monitor }).catch(() => null);
      if (stopped || found === null) return;
      over = found;
      timer = setTimeout(follow, 50);
    };
    void follow();
    return () => {
      stopped = true;
      clearTimeout(timer);
      over = false;
    };
  });

  function key(e: KeyboardEvent) {
    if (e.key === "Escape") return void invoke("cancel_selection");
    const by = arrowStep(e.key, e.shiftKey);
    if (by && tracing) {
      e.preventDefault();
      return nudge(by);
    }
    // Par position : sur un clavier français, les chiffres demandent Maj.
    const choice = ({ Digit1: "region", Digit2: "window", Digit3: "screen", Digit4: "scroll" } as const)[e.code as "Digit1"];
    if (choice && !e.metaKey && !e.ctrlKey) choose(choice);
  }

  onMount(() => {
    const window_ = getCurrentWebviewWindow();
    const unlisten = window_.listen<FrameInfo>("frame-ready", (e) => load(e.payload));
    // Fenêtre créée après la capture (mode à la demande) : elle réclame l'image elle-même.
    unlisten
      .then(() => invoke<FrameInfo | null>("overlay_ready", { monitor }))
      .then((info) => info && load(info));
    const unlistenRelease = window_.listen("frame-released", releaseFrame);
    const unlistenMode = window_.listen<Mode>("mode-changed", (e) => {
      mode = e.payload;
      selection = pixels = start = null;
      hovered = null;
      dragging = false;
      forget();
    });
    return () => {
      void unlisten.then((stop) => stop());
      void unlistenRelease.then((stop) => stop());
      void unlistenMode.then((stop) => stop());
    };
  });
</script>

<svelte:window onkeydown={key} />

<!-- svelte-ignore a11y_no_static_element_interactions -->
<div
  class="surface"
  onpointerdown={(e) => {
    if (e.button !== 0 || !frame || !tracing) return;
    (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
    locate(e);
    start = cursor;
    dragging = true;
    stretch();
  }}
  onpointermove={(e) => {
    if (mode === "window") return point(e);
    if (mode === "screen") return;
    update(e);
    if (mode === "scroll") {
      if (drawn) hovered = null;
      else point(e);
    }
  }}
  onpointerleave={() => {
    hovered = null;
    if (!start) cursor = null;
  }}
  onpointerover={(e) => {
    if ((e.target as Element).closest(".bar")) hovered = cursor = null;
  }}
  onpointerup={(e) => {
    if (mode === "window") return void pick(e);
    if (mode === "screen") {
      if (e.button === 0) void complete("finish_screen");
      return;
    }
    if (mode === "scroll" && !drawn) {
      start = selection = pixels = null;
      dragging = false;
      return void pick(e);
    }
    void finish(e);
  }}
>
  <canvas bind:this={canvas}></canvas>
  {#if mode === "screen"}
    {#if over && frame}
      <div class="screen target"></div>
      <div class="size" style:left="8px" style:bottom="8px">Écran · {frame.width} × {frame.height}</div>
    {:else}
      <div class="shade"></div>
    {/if}
    <div class="hint">Cliquez sur l'écran à capturer · Échap pour annuler</div>
  {:else if windows}
    {#if hovered}
      <div class="selection target" style:left="{hovered.box.x}px" style:top="{hovered.box.y}px" style:width="{hovered.box.width}px" style:height="{hovered.box.height}px"></div>
      <div class="size" style:left="{Math.max(0, hovered.box.x) + 8}px" style:top="{Math.max(0, hovered.box.y) + 8}px">
        {hovered.app} · {hovered.width} × {hovered.height}
      </div>
    {:else}
      <div class="shade"></div>
    {/if}
    <div class="hint">
      {mode === "scroll" ? `Cliquez sur la fenêtre à faire défiler, ou tracez une zone · ${SCROLL_HINT}` : "Cliquez sur une fenêtre · Échap pour annuler"}
    </div>
  {:else if selection && pixels}
    <div
      class="selection"
      style:left="{selection.x}px"
      style:top="{selection.y}px"
      style:width="{selection.width}px"
      style:height="{selection.height}px"
    ></div>
    <div class="size" style:left="{selection.x}px" style:top="{selection.y + selection.height + 6}px">
      {pixels.width} × {pixels.height}
    </div>
  {:else}
    <div class="shade"></div>
    <div class="hint">
      {mode === "scroll"
        ? `Tracez la zone qui défile · ${SCROLL_HINT}`
        : "Tracez une zone · flèches pour ajuster au pixel · Échap pour annuler"}
    </div>
  {/if}
  {#if tracing && frame && cursor}
    <Loupe source={canvas} {cursor} at={{ x: (cursor.x * innerWidth) / frame.width, y: (cursor.y * innerHeight) / frame.height }} />
  {/if}
  {#if frame?.bar}
    <div hidden={dragging}>
      <!-- Recréée à chaque capture : elle relit les réglages. -->
      {#key frame.session}
        <Bar bind:this={bar} {mode} {choose} />
      {/key}
    </div>
  {/if}
</div>

<style>
  :global(html, body) {
    margin: 0;
    overflow: hidden;
    background: #000;
    user-select: none;
    -webkit-user-select: none;
  }
  .surface {
    position: fixed;
    inset: 0;
    cursor: crosshair;
    touch-action: none;
  }
  canvas {
    width: 100%;
    height: 100%;
    display: block;
  }
  .shade {
    position: absolute;
    inset: 0;
    background: rgb(0 0 0 / 35%);
  }
  .selection {
    position: absolute;
    outline: 1px solid #fff;
    box-shadow: 0 0 0 100vmax rgb(0 0 0 / 35%);
  }
  .screen {
    position: absolute;
    inset: 0;
  }
  .target {
    outline: 3px solid #0090ff;
    outline-offset: -3px;
    background: rgb(0 144 255 / 18%);
  }
  .size,
  .hint {
    position: absolute;
    font: 13px system-ui, sans-serif;
    color: #fff;
    background: rgb(0 0 0 / 75%);
    padding: 3px 8px;
    border-radius: 4px;
    pointer-events: none;
    white-space: nowrap;
  }
  .hint {
    left: 50%;
    bottom: 48px;
    transform: translateX(-50%);
  }
</style>
