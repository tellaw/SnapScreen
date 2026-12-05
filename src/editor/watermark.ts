// Filigrane de la version gratuite. Le cœur dit s'il s'impose.
import { invoke } from "@tauri-apps/api/core";
import Konva from "konva";
import mark from "../assets/watermark.png";
import type { Box } from "./model/document";
import { watermarkBox } from "./model/watermark";

export async function loadWatermark(): Promise<HTMLImageElement | null> {
  if (!(await invoke<boolean>("watermark_required"))) return null;
  const image = new Image();
  image.src = mark;
  await image.decode();
  return image;
}

export const watermarkNode = (image: HTMLImageElement, area: Box) =>
  new Konva.Image({ image, ...watermarkBox(area, image.naturalWidth / image.naturalHeight), listening: false });
