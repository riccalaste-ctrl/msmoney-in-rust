/** Navigazione da tastiera tra i nodi del Sankey (frecce, Home, End). */
export interface NavNode {
  id: string;
  x0: number;
  y0: number;
  y1: number;
}

/** Due nodi sono nella stessa colonna se la loro x differisce meno di così. */
const COLUMN_TOLERANCE = 1;

/**
 * Ordine di lettura del layout: colonne da sinistra a destra, poi dall'alto.
 * DOM e tabella seguono questo ordine, così la sequenza coincide col disegno.
 */
export function layoutOrder<T extends { id: string; x0?: number; y0?: number }>(
  nodes: T[],
): T[] {
  return [...nodes].sort((a, b) => (a.x0 ?? 0) - (b.x0 ?? 0) || (a.y0 ?? 0) - (b.y0 ?? 0));
}

function center(node: NavNode): number {
  return (node.y0 + node.y1) / 2;
}

/**
 * Nodo da raggiungere premendo `key`. Il layout arriva da d3-sankey: le colonne
 * sono le x, l'ordine verticale è dato da y0/y1. Restituisce null se non c'è
 * destinazione, così il tasto non viene consumato inutilmente.
 */
export function nextNodeId(nodes: NavNode[], current: string | null, key: string): string | null {
  if (nodes.length === 0) return null;
  const ordered = [...nodes].sort((a, b) => a.x0 - b.x0 || a.y0 - b.y0);
  const first = ordered[0]?.id ?? null;
  const last = ordered[ordered.length - 1]?.id ?? null;
  if (key === "Home") return first;
  if (key === "End") return last;

  const active = nodes.find((node) => node.id === current);
  if (!active) {
    if (key === "ArrowRight" || key === "ArrowDown") return first;
    if (key === "ArrowLeft" || key === "ArrowUp") return last;
    return null;
  }

  if (key === "ArrowRight" || key === "ArrowLeft") {
    const direction = key === "ArrowRight" ? 1 : -1;
    const candidates = nodes.filter((node) => (node.x0 - active.x0) * direction > COLUMN_TOLERANCE);
    if (candidates.length === 0) return null;
    const nearest = Math.min(...candidates.map((node) => Math.abs(node.x0 - active.x0)));
    const column = candidates
      .filter((node) => Math.abs(Math.abs(node.x0 - active.x0) - nearest) <= COLUMN_TOLERANCE)
      .sort((a, b) => Math.abs(center(a) - center(active)) - Math.abs(center(b) - center(active)));
    return column[0]?.id ?? null;
  }

  if (key === "ArrowDown" || key === "ArrowUp") {
    const direction = key === "ArrowDown" ? 1 : -1;
    const column = nodes
      .filter(
        (node) =>
          Math.abs(node.x0 - active.x0) <= COLUMN_TOLERANCE &&
          (center(node) - center(active)) * direction > 0.5,
      )
      .sort((a, b) => Math.abs(center(a) - center(active)) - Math.abs(center(b) - center(active)));
    return column[0]?.id ?? null;
  }

  return null;
}
