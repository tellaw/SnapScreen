/** Nom proposé à l'export : celui donné à la capture, sinon sa date et son heure. */
export function exportName(title: string | null, createdAt: number): string {
  if (title?.trim()) return title.trim();
  const d = new Date(createdAt);
  const two = (n: number) => String(n).padStart(2, "0");
  return `Capture ${d.getFullYear()}-${two(d.getMonth() + 1)}-${two(d.getDate())} ${two(d.getHours())}.${two(d.getMinutes())}.${two(d.getSeconds())}`;
}

/** Date portée par le nom d'un fichier de capture, à défaut maintenant. */
export const createdAt = (name: string, now: number) => Number(/^Capture-(\d+)\.png$/.exec(name)?.[1] ?? now);
