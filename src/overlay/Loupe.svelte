<script lang="ts">
  import { loupeAt, type Point } from "./geometry";

  interface Props {
    /** Image figée de l'écran. */
    source: HTMLCanvasElement;
    /** Point visé, en pixels de l'image. */
    cursor: Point;
    /** Le même, à l'écran. */
    at: Point;
  }
  let { source, cursor, at }: Props = $props();

  /** Pixels montrés de côté, agrandis à `SIZE`. */
  const SPAN = 16;
  const SIZE = 128;

  let canvas: HTMLCanvasElement;
  const place = $derived(loupeAt(at, { width: innerWidth, height: innerHeight }, { width: SIZE, height: SIZE + 24 }));

  $effect(() => {
    const context = canvas.getContext("2d")!;
    context.imageSmoothingEnabled = false;
    context.fillStyle = "#000";
    context.fillRect(0, 0, SIZE, SIZE);
    context.drawImage(source, cursor.x - SPAN / 2, cursor.y - SPAN / 2, SPAN, SPAN, 0, 0, SIZE, SIZE);
  });
</script>

<div class="loupe" style:left="{place.x}px" style:top="{place.y}px">
  <div class="view">
    <canvas bind:this={canvas} width={SIZE} height={SIZE}></canvas>
    <!-- Les traits passent entre deux pixels : là où la sélection s'arrête. -->
    <i class="across"></i>
    <i class="down"></i>
  </div>
  <span>{cursor.x} , {cursor.y}</span>
</div>

<style>
  .loupe {
    position: absolute;
    overflow: hidden;
    border: 2px solid #fff;
    border-radius: 10px;
    background: rgb(0 0 0 / 85%);
    box-shadow: 0 6px 20px rgb(0 0 0 / 45%);
    color: #fff;
    font: 12px/24px system-ui, sans-serif;
    text-align: center;
    pointer-events: none;
  }
  .view {
    position: relative;
    width: 128px;
    height: 128px;
  }
  canvas {
    display: block;
  }
  i {
    position: absolute;
    background: #0090ff;
    box-shadow: 0 0 0 0.5px rgb(255 255 255 / 70%);
  }
  .across {
    top: 63.5px;
    left: 0;
    width: 100%;
    height: 1px;
  }
  .down {
    top: 0;
    left: 63.5px;
    width: 1px;
    height: 100%;
  }
</style>
