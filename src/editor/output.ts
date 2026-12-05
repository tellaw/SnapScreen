// Image aplatie, copie et export : partagés par l'éditeur et la bibliothèque.
import { invoke } from "@tauri-apps/api/core";
import Konva from "konva";
import type { Doc } from "./model/document";
import { dimming, loadPictures, nodeFor } from "./shapes";
import { loadWatermark, watermarkNode } from "./watermark";

export const FORMATS = [
  { id: "png", label: "PNG" },
  { id: "jpg", label: "JPG" },
  { id: "webp", label: "WebP" },
] as const;
export type Format = (typeof FORMATS)[number]["id"];

export async function loadImage(bytes: ArrayBuffer): Promise<{ image: HTMLImageElement; release: () => void }> {
  const url = URL.createObjectURL(new Blob([bytes], { type: "image/png" }));
  const image = new Image();
  image.src = url;
  await image.decode();
  return { image, release: () => URL.revokeObjectURL(url) };
}

/**
 * Image annotée à la résolution d'origine, en PNG. `marked` : destinée à sortir de
 * SnapScreen, elle reçoit le filigrane de la version gratuite.
 */
export async function flatten(image: HTMLImageElement, doc: Doc, marked = true): Promise<Uint8Array> {
  await loadPictures(doc.items);
  const watermark = marked ? await loadWatermark() : null;
  const area = doc.crop ?? { x: 0, y: 0, width: image.naturalWidth, height: image.naturalHeight };
  const target = new Konva.Stage({ container: document.createElement("div"), width: area.width, height: area.height });
  const layer = new Konva.Layer({ x: -area.x, y: -area.y });
  layer.add(new Konva.Image({ image }));
  const dim = dimming(doc.items, image);
  if (dim) layer.add(dim);
  for (const item of doc.items) layer.add(nodeFor(item, doc.items, image));
  if (watermark) layer.add(watermarkNode(watermark, area));
  target.add(layer);
  const canvas = target.toCanvas({ pixelRatio: 1 });
  const blob = await new Promise<Blob | null>((done) => canvas.toBlob(done, "image/png"));
  target.destroy();
  if (!blob) throw new Error("image trop grande");
  return new Uint8Array(await blob.arrayBuffer());
}

export const copyImage = (png: Uint8Array) => invoke<void>("copy_image", png);

/** Enregistre dans Téléchargements et rend le nom du fichier créé. */
export const exportImage = (png: Uint8Array, format: Format, stem: string) =>
  invoke<string>("export_image", png, { headers: { format, stem: encodeURIComponent(stem) } });
