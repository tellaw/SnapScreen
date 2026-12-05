// Commandes choisies dans le menu en haut de l'écran : `src-tauri/src/menu.rs` les
// envoie à la fenêtre de travail au premier plan.

/** Rend de quoi cesser d'écouter. */
export function onMenu(run: (action: string) => void): () => void {
  const heard = (e: Event) => run((e as CustomEvent<string>).detail);
  window.addEventListener("snapscreen-menu", heard);
  return () => window.removeEventListener("snapscreen-menu", heard);
}
