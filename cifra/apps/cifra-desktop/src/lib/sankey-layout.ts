/**
 * Ordine verticale dei nodi del Sankey.
 *
 * Le categorie sono raggruppate sotto il gruppo che le finanzia (essenziali,
 * variabili, risparmio) e, dentro il gruppo, ordinate per importo. Senza questo
 * ordinamento il layout può intervallare categorie di gruppi diversi: i rami
 * finali si incrociano e diventano difficili da seguire.
 */
export interface LayoutNode {
  id: string;
  kind: string;
  amount: number;
}

export interface LayoutLink {
  source: string;
  target: string;
}

const GROUP_KINDS = new Set(["group"]);

export function sankeyNodeOrder(nodes: LayoutNode[], links: LayoutLink[]): Map<string, number> {
  const groups = nodes
    .filter((node) => GROUP_KINDS.has(node.kind))
    .sort((a, b) => b.amount - a.amount || a.id.localeCompare(b.id));
  const groupRank = new Map(groups.map((node, index) => [node.id, index]));

  const parentGroup = new Map<string, string>();
  for (const link of links) {
    if (groupRank.has(link.source)) parentGroup.set(link.target, link.source);
  }

  const maxAmount = Math.max(1, ...nodes.map((node) => node.amount));
  const fallback = new Map(nodes.map((node, index) => [node.id, 1000 + index]));

  return new Map(
    nodes.map((node) => {
      // Il risparmio non ha figli: sta in cima alla colonna finale, così il ramo
      // diretto dal centro non attraversa i flussi delle spese.
      if (node.kind === "savings") return [node.id, -1];

      const rank = groupRank.get(node.id);
      if (rank !== undefined) return [node.id, rank];

      const parent = parentGroup.get(node.id);
      if (parent !== undefined) {
        return [node.id, 100 + (groupRank.get(parent) ?? 0) * 100 + (1 - node.amount / maxAmount)];
      }

      return [node.id, fallback.get(node.id) ?? 0];
    }),
  );
}
