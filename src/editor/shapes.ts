// Vue Konva du document. Sert à l'écran comme à l'export.
import Konva from "konva";
import { pixelBox, pixelate, stepNumber, hasTail, type Box, type Item, type Style } from "./model/document";
import { arrowPath, bubblePath, shapePath, textArea } from "./model/geometry";
import { link, sourceBox } from "./model/magnifier";
import { family } from "./model/style";

/** La vue est reconstruite à chaque mouvement : les flous déjà calculés sont gardés. */
const patches = new Map<string, HTMLCanvasElement>();

function patchFor(image: HTMLImageElement, box: Box, block: number): HTMLCanvasElement {
  const key = [image.src, box.x, box.y, box.width, box.height, block].join();
  let patch = patches.get(key);
  if (patch) return patch;
  patch = document.createElement("canvas");
  patch.width = box.width;
  patch.height = box.height;
  const context = patch.getContext("2d", { willReadFrequently: true })!;
  context.drawImage(image, box.x, box.y, box.width, box.height, 0, 0, box.width, box.height);
  const pixels = context.getImageData(0, 0, box.width, box.height);
  pixelate(pixels.data, box.width, box.height, block);
  context.putImageData(pixels, 0, 0);
  if (patches.size >= 32) patches.delete(patches.keys().next().value!);
  patches.set(key, patch);
  return patch;
}

/** Images collées, décodées d'avance : les nœuds se construisent sans attendre. */
const pictures = new Map<string, HTMLImageElement>();

export async function loadPictures(items: Item[]): Promise<void> {
  await Promise.all(
    items.map(async (item) => {
      if (item.type !== "image" || pictures.has(item.src)) return;
      const picture = new Image();
      picture.src = item.src;
      await picture.decode();
      pictures.set(item.src, picture);
    }),
  );
}

const shadowOf = ({ shadow }: Style) =>
  shadow ? { shadowColor: "#000", shadowOpacity: shadow.opacity, shadowBlur: shadow.blur, shadowOffsetX: 0, shadowOffsetY: shadow.distance } : {};

/** Fond, contour et ombre d'une surface fermée. Sans fond, l'intérieur reste traversable. */
function surface(style: Style) {
  const stroked = style.stroke !== null && style.strokeWidth > 0;
  return {
    fill: style.fill ?? "#000",
    fillEnabled: style.fill !== null,
    stroke: style.stroke ?? "#000",
    strokeEnabled: stroked,
    strokeWidth: style.strokeWidth,
    hitStrokeWidth: Math.max(24, style.strokeWidth),
    lineJoin: "round",
    lineCap: "round",
    ...shadowOf(style),
    // Une seule ombre : celle du fond quand il y en a un.
    shadowForStrokeEnabled: style.fill === null,
  } as const;
}

const line = (style: Style) =>
  ({
    stroke: style.stroke ?? "#e5484d",
    strokeWidth: Math.max(1, style.strokeWidth),
    hitStrokeWidth: Math.max(24, style.strokeWidth),
    lineCap: "round",
    lineJoin: "round",
    ...shadowOf(style),
  }) as const;

/**
 * Groupe dont la boîte de sélection est `width` × `height`, sans compter ce qui
 * déborde (pointe d'une bulle, ombre) : les poignées suivent la géométrie.
 */
function boxed(attributes: Konva.ContainerConfig, width: number, height: number): Konva.Group {
  const group = new Konva.Group(attributes);
  const measure = group.getClientRect.bind(group);
  group.getClientRect = (config) => (config?.skipTransform ? { x: 0, y: 0, width, height } : measure(config));
  return group;
}

function label(style: Style, text: string, area: Partial<Box>, attributes: Konva.TextConfig = {}) {
  return new Konva.Text({
    ...area,
    text,
    fontFamily: family(style.font),
    fontSize: style.fontSize,
    fontStyle: `${style.italic ? "italic " : ""}${style.bold ? "bold" : "normal"}`,
    fill: style.textColor,
    align: "center",
    verticalAlign: "middle",
    listening: false,
    ...attributes,
  });
}

/** Encombrement d'un texte non contraint. */
export function measure(style: Style, text: string) {
  const node = label(style, text || "Texte", {});
  const size = { width: node.width(), height: node.height() };
  node.destroy();
  return size;
}

/** Disque portant un numéro ou un symbole. */
function badge(common: Konva.ContainerConfig, style: Style, symbol: string) {
  const radius = style.fontSize * 0.75;
  const group = new Konva.Group(common);
  group.add(
    new Konva.Circle({ radius, ...surface(style), hitStrokeWidth: style.strokeWidth }),
    label(style, symbol, { x: -radius, y: -radius, width: radius * 2, height: radius * 2 }, { fontSize: style.fontSize * 0.85, fontStyle: "bold" }),
  );
  return group;
}

const SYMBOLS = { check: "✓", cross: "✕", excl: "!", question: "?" };

/** Nœud d'un objet. Son `id` est celui de l'objet. */
export function nodeFor(item: Item, items: Item[], image: HTMLImageElement): Konva.Group | Konva.Shape {
  const style = item.style;
  const common = { id: item.id, name: "item", rotation: item.rotation ?? 0 };

  switch (item.type) {
    case "shape": {
      const group = boxed({ ...common, x: item.x, y: item.y }, item.width, item.height);
      group.add(new Konva.Path({ data: shapePath(item.shape, item.width, item.height, style.radius), ...surface(style) }));
      return group;
    }
    case "bubble": {
      const group = boxed({ ...common, x: item.x, y: item.y }, item.width, item.height);
      const tail: [number, number] = hasTail(item.shape) ? [item.tail[0] - item.x, item.tail[1] - item.y] : [0, 0];
      group.add(
        new Konva.Path({ data: bubblePath(item.shape, item.width, item.height, style.radius, tail), ...surface(style) }),
        label(style, item.text, textArea(item.shape, item.width, item.height)),
      );
      return group;
    }
    case "arrow": {
      if (item.shape === "line") return new Konva.Line({ ...common, ...line(style), points: item.points });
      if (item.shape === "arrow" || item.shape === "double") {
        const head = Math.max(14, style.strokeWidth * 3);
        return new Konva.Arrow({ ...common, ...line(style), points: item.points, fill: style.stroke ?? "#e5484d", pointerLength: head, pointerWidth: head, pointerAtBeginning: item.shape === "double" });
      }
      const data = arrowPath(item.shape, item.points, style.strokeWidth, item.control);
      return new Konva.Path({ ...common, data, ...(item.shape === "block" ? surface(style) : { ...line(style), fillEnabled: false }) });
    }
    case "pen":
      return new Konva.Line({ ...common, ...line(style), points: item.points, tension: 0.3 });
    case "highlighter":
      // « multiply » laisse lisible le texte surligné.
      return new Konva.Line({ ...common, ...line(style), points: item.points, lineCap: "butt", opacity: 0.6, globalCompositeOperation: "multiply" });
    case "text":
      return new Konva.Text({
        ...common,
        x: item.x,
        y: item.y,
        text: item.text,
        fontFamily: family(style.font),
        fontSize: style.fontSize,
        fontStyle: `${style.italic ? "italic " : ""}${style.bold ? "bold" : "normal"}`,
        fill: style.textColor,
        stroke: style.stroke ?? undefined,
        strokeWidth: style.stroke ? style.strokeWidth : 0,
        fillAfterStrokeEnabled: true,
        lineJoin: "round",
        ...shadowOf(style),
      });
    case "step":
      return badge({ ...common, x: item.x, y: item.y }, style, String(stepNumber(items, item.id)));
    case "badge":
      return badge({ ...common, x: item.x, y: item.y }, style, SYMBOLS[item.shape]);
    case "stamp":
      return new Konva.Text({ ...common, x: item.x, y: item.y, text: item.symbol, fontSize: style.fontSize, offsetX: style.fontSize / 2, offsetY: style.fontSize / 2, ...shadowOf(style) });
    case "image": {
      const picture = pictures.get(item.src);
      if (!picture) return new Konva.Rect({ ...common, x: item.x, y: item.y, width: item.width, height: item.height, fill: "#808080" });
      return new Konva.Image({
        ...common,
        x: item.x,
        y: item.y,
        width: item.width,
        height: item.height,
        image: picture,
        stroke: style.stroke ?? undefined,
        strokeEnabled: style.stroke !== null && style.strokeWidth > 0,
        strokeWidth: style.strokeWidth,
        shadowForStrokeEnabled: false,
        ...shadowOf(style),
      });
    }
    case "blur": {
      const box = pixelBox(item, image.naturalWidth, image.naturalHeight);
      const node: Konva.Shape = box
        ? new Konva.Image({ ...box, image: patchFor(image, box, item.block) })
        : new Konva.Rect({ x: item.x, y: item.y, width: item.width, height: item.height });
      node.setAttrs({ id: item.id, name: "item" });
      return node;
    }
    case "spotlight": {
      // L'assombrissement est commun à tous : voir `dimming`. Ici, le contour saisissable.
      const group = boxed({ ...common, x: item.x, y: item.y }, item.width, item.height);
      group.add(new Konva.Path({ data: shapePath("rect", item.width, item.height, style.radius), ...surface({ ...style, fill: null, shadow: null }), strokeEnabled: true, stroke: style.stroke ?? "rgba(0,0,0,0)" }));
      return group;
    }
    case "magnifier": {
      const group = boxed({ ...common, x: item.x, y: item.y }, item.width, item.height);
      const [a, b] = [item.width / 2, item.height / 2];
      const m = item.magnification;
      const round = item.lens !== "rect";
      const corner = Math.min(10, item.width / 4, item.height / 4);
      const edge = { stroke: style.stroke ?? "#e5484d", strokeEnabled: style.stroke !== null && style.strokeWidth > 0, strokeWidth: style.strokeWidth };
      const face = (extra: object) =>
        round
          ? new Konva.Ellipse({ x: a, y: b, radiusX: Math.abs(a), radiusY: Math.abs(b), ...extra })
          : new Konva.Rect({ width: item.width, height: item.height, cornerRadius: corner, ...extra });
      const lens = new Konva.Group({
        clipFunc: (context) => {
          if (round) context.ellipse(a, b, Math.abs(a), Math.abs(b), 0, 0, Math.PI * 2);
          else context.roundRect(0, 0, item.width, item.height, corner);
        },
      });
      lens.add(
        new Konva.Rect({ width: item.width, height: item.height, fill: "#808080" }),
        new Konva.Image({ image, x: a - item.source[0] * m, y: b - item.source[1] * m, scaleX: m, scaleY: m }),
      );
      // Ce qui est flouté le reste une fois grossi : la loupe ne révèle rien.
      for (const other of items) {
        const hidden = other.type === "blur" ? pixelBox(other, image.naturalWidth, image.naturalHeight) : null;
        if (!hidden || other.type !== "blur") continue;
        lens.add(
          new Konva.Image({
            image: patchFor(image, hidden, other.block),
            x: a + (hidden.x - item.source[0]) * m,
            y: b + (hidden.y - item.source[1]) * m,
            width: hidden.width * m,
            height: hidden.height * m,
            imageSmoothingEnabled: false,
          }),
        );
      }
      // La zone d'origine et le trait : fixes sur l'image quand la loupe se déplace.
      const callout = new Konva.Group({ listening: false });
      const draw = () => {
        if (!item.lens) return;
        const area = sourceBox(item);
        const at = { x: group.x(), y: group.y(), width: item.width, height: item.height };
        const within = { x: area.x - at.x, y: area.y - at.y, width: area.width, height: area.height };
        callout.destroyChildren();
        const joined = link(area, at, item.lens);
        if (joined) callout.add(new Konva.Line({ points: joined.map((v, i) => v - (i % 2 ? at.y : at.x)), ...edge }));
        callout.add(
          round
            ? new Konva.Ellipse({ x: within.x + within.width / 2, y: within.y + within.height / 2, radiusX: within.width / 2, radiusY: within.height / 2, ...edge })
            : new Konva.Rect({ ...within, cornerRadius: corner / m, ...edge }),
        );
      };
      group.add(callout);
      // Sous la lentille : porte l'ombre.
      group.add(face({ fill: "#808080", ...shadowOf(style) }), lens, face(edge));
      group.on("dragmove", draw);
      draw();
      return group;
    }
  }
}

/** Assombrit l'image hors des zones « spotlight ». `null` s'il n'y en a pas. */
export function dimming(items: Item[], image: HTMLImageElement): Konva.Shape | null {
  const spots = items.filter((i) => i.type === "spotlight");
  if (!spots.length) return null;
  const [width, height] = [image.naturalWidth, image.naturalHeight];
  return new Konva.Shape({
    listening: false,
    sceneFunc: (context) => {
      const c = context._context;
      c.save();
      // Découpes successives « tout sauf cette zone » : leur union reste claire,
      // même quand deux zones se chevauchent.
      for (const spot of spots) {
        const outside = new Path2D();
        outside.rect(0, 0, width, height);
        const placed = new DOMMatrix().translate(spot.x, spot.y);
        outside.addPath(new Path2D(shapePath("rect", spot.width, spot.height, spot.style.radius)), placed);
        c.clip(outside, "evenodd");
      }
      c.fillStyle = `rgba(0,0,0,${Math.max(...spots.map((s) => s.dim))})`;
      c.fillRect(0, 0, width, height);
      c.restore();
    },
  });
}
