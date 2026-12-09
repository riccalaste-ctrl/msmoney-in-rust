import { useMemo, useRef, useState } from "react";
import { sankey, sankeyLinkHorizontal } from "d3-sankey";
import type { SankeyDto } from "../bindings.specta";
import type { SankeyNodeDto } from "../bindings.specta";
import { formatMoney } from "../lib/format";
import { it, tr } from "../lib/i18n";
import { sankeyNodeOrder } from "../lib/sankey-layout";
import { layoutOrder, nextNodeId, type NavNode } from "../lib/sankey-nav";
import { Icon } from "./Icons";

interface FlowNode {
  id: string;
  label: string;
  kind: string;
  amount: number;
  order?: number;
  value?: number;
  x0?: number;
  x1?: number;
  y0?: number;
  y1?: number;
}

interface FlowLink {
  source: string | number | FlowNode;
  target: string | number | FlowNode;
  value: number;
  width?: number;
  y0?: number;
  y1?: number;
}

const WIDTH = 1040;
const HEIGHT = 350;
const kindColor: Record<string, string> = {
  income_source: "var(--cat-2)",
  income_hub: "var(--brand-600)",
  group: "var(--cat-1)",
  category: "var(--cat-1)",
  deficit: "var(--neg)",
  savings: "var(--cat-6)",
};

/** Tabella alternativa: stessa informazione del grafico, senza dipendere dal colore. */
export function SankeyTable({ nodes, privacy }: { nodes: SankeyNodeDto[]; privacy: boolean }) {
  return (
    <div
      className="max-h-[330px] overflow-auto"
      tabIndex={0}
      role="region"
      aria-label={tr("Tabella equivalente del grafico dei flussi")}
    >
      <table className="grid">
        <caption className="sr-only">{tr("Tabella equivalente del grafico dei flussi")}</caption>
        <thead>
          <tr>
            <th scope="col">{tr("Nodo")}</th>
            <th scope="col" className="text-right">
              {tr("Importo")}
            </th>
          </tr>
        </thead>
        <tbody>
          {nodes.map((node) => (
            <tr key={node.id}>
              <td>{node.label}</td>
              <td className="tnum text-right">
                {privacy ? "•••••" : formatMoney(node.amount.minor, node.amount.currency)}
              </td>
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
}

export function SankeyChart({
  data,
  privacy,
  onOpenLedger,
  onOpenNode,
  openLabel,
}: {
  data: SankeyDto;
  privacy: boolean;
  onOpenLedger: (label: string) => void;
  /** Se presente, il clic su un nodo apre il dettaglio invece del registro. */
  onOpenNode?: (node: SankeyNodeDto) => void;
  openLabel?: string;
}) {
  const actionLabel = openLabel ?? tr("Apri il registro");
  const [table, setTable] = useState(false);
  const [focus, setFocus] = useState<string | null>(null);
  const nodeRefs = useRef(new Map<string, SVGGElement>());

  const graph = useMemo(() => {
    const nodes: FlowNode[] = data.nodes.map((node) => ({
      id: node.id,
      label: node.label,
      kind: node.kind,
      amount: node.amount.minor,
    }));
    const links: FlowLink[] = data.links
      .filter((link) => link.amount.minor > 0)
      .map((link) => ({
        source: link.source,
        target: link.target,
        value: link.amount.minor,
      }));
    if (nodes.length === 0 || links.length === 0) return null;
    const order = sankeyNodeOrder(
      nodes,
      links.map((link) => ({ source: String(link.source), target: String(link.target) })),
    );
    try {
      const layout = sankey<FlowNode, FlowLink>()
        .nodeId((node) => node.id)
        .nodeWidth(11)
        .nodePadding(15)
        .nodeSort((a, b) => (a.order ?? 0) - (b.order ?? 0))
        .extent([
          [4, 8],
          [WIDTH - 178, HEIGHT - 8],
        ]);
      return layout({
        nodes: nodes.map((node) => ({ ...node, order: order.get(node.id) ?? 0 })),
        links: links.map((link) => ({ ...link })),
      });
    } catch {
      return null;
    }
  }, [data]);

  const orderedNodes = useMemo(() => layoutOrder(graph?.nodes ?? []), [graph]);

  // La tabella usa gli stessi nodi del disegno, nello stesso ordine di lettura.
  const tableNodes = useMemo(() => {
    const byId = new Map(data.nodes.map((node) => [node.id, node]));
    return orderedNodes
      .map((node) => byId.get(node.id))
      .filter((node): node is SankeyNodeDto => Boolean(node));
  }, [orderedNodes, data.nodes]);

  const navNodes = useMemo<NavNode[]>(
    () =>
      orderedNodes.map((node) => ({
        id: node.id,
        x0: node.x0 ?? 0,
        y0: node.y0 ?? 0,
        y1: node.y1 ?? 0,
      })),
    [orderedNodes],
  );

  const moveFocus = (currentId: string, key: string): boolean => {
    const next = nextNodeId(navNodes, currentId, key);
    if (!next) return false;
    setFocus(next);
    nodeRefs.current.get(next)?.focus();
    return true;
  };

  if (!graph) {
    return <p className="py-10 text-center text-[13px] text-muted">{tr("Nessun flusso nel periodo.")}</p>;
  }

  const path = sankeyLinkHorizontal<FlowNode, FlowLink>();
  const total = Math.max(1, data.total_income.minor);

  return (
    <div>
      <div className="mb-3 flex items-center justify-between gap-3">
        <div className="flex gap-4 text-[11px] text-ink-2">
          <span className="flex items-center gap-1.5">
            <i className="h-2 w-2 rounded-full bg-brand" /> {tr("Entrate")}{" "}
            {privacy ? "•••••" : formatMoney(data.total_income.minor, data.total_income.currency)}
          </span>
          <span className="flex items-center gap-1.5">
            <i className="h-2 w-2 rounded-full bg-neg" /> {tr("Uscite")}{" "}
            {privacy ? "•••••" : formatMoney(data.total_expenses.minor, data.total_expenses.currency)}
          </span>
          {data.deficit.minor > 0 && (
            <span className="flex items-center gap-1.5 text-warn">
              <Icon name="alert" size={13} /> {tr("Disavanzo")}{" "}
              {privacy ? "•••••" : formatMoney(data.deficit.minor, data.deficit.currency)}
            </span>
          )}
        </div>
        <button
          type="button"
          className="btn btn-ghost h-7 px-2 text-[12px]"
          aria-pressed={table}
          aria-controls="sankey-view"
          onClick={() => setTable((v) => !v)}
        >
          <Icon name={table ? "analysis" : "table"} size={14} />
          {table ? it.actions.chart : it.actions.table}
        </button>
      </div>

      <div id="sankey-view">
        {table ? (
          <SankeyTable nodes={tableNodes} privacy={privacy} />
        ) : (
          <svg
            viewBox={`0 0 ${WIDTH} ${HEIGHT}`}
            className="w-full"
            role="group"
            aria-label={tr("Flussi di entrate e uscite del periodo")}
          >
            <g>
              {graph.links.map((link, index) => {
                const d = path(link);
                if (!d) return null;
                const sourceNode = link.source as FlowNode;
                const targetNode = link.target as FlowNode;
                const active = focus === sourceNode.id || focus === targetNode.id;
                const dim = focus !== null && !active;
                return (
                  <path
                    key={`${sourceNode.id}-${targetNode.id}-${index}`}
                    d={d}
                    fill="none"
                    stroke={kindColor[sourceNode.kind] ?? "var(--cat-8)"}
                    strokeOpacity={dim ? 0.08 : active ? 0.55 : 0.28}
                    strokeWidth={Math.max(1, link.width ?? 1)}
                  />
                );
              })}
            </g>
            <g>
              {orderedNodes.map((node) => {
                const x0 = node.x0 ?? 0;
                const x1 = node.x1 ?? 0;
                const y0 = node.y0 ?? 0;
                const y1 = node.y1 ?? 0;
                const label = node.label.length > 22 ? `${node.label.slice(0, 21)}…` : node.label;
                const lastColumn = x1 > WIDTH - 190;
                // Area di puntamento minima 24×24 px anche per i nodi sottili.
                const hitY = Math.min(y0, (y0 + y1) / 2 - 12);
                const hitHeight = Math.max(24, y1 - y0);
                const hitWidth = Math.max(24, x1 - x0 + 12);
                return (
                  <g
                    key={node.id}
                    ref={(element) => {
                      if (element) nodeRefs.current.set(node.id, element);
                      else nodeRefs.current.delete(node.id);
                    }}
                    tabIndex={0}
                    role="button"
                    data-node-id={node.id}
                    aria-label={`${node.label}: ${privacy ? tr("importo nascosto") : formatMoney(node.amount, data.total_income.currency)}. ${actionLabel}`}
                    className="cursor-pointer"
                    onMouseEnter={() => setFocus(node.id)}
                    onMouseLeave={() => setFocus(null)}
                    onFocus={() => setFocus(node.id)}
                    onBlur={() => setFocus(null)}
                    onClick={() => {
                      const source = data.nodes.find((entry) => entry.id === node.id);
                      if (onOpenNode && source) onOpenNode(source);
                      else onOpenLedger(node.label);
                    }}
                    onKeyDown={(event) => {
                      if (event.key === "Enter" || event.key === " ") {
                        event.preventDefault();
                        const source = data.nodes.find((entry) => entry.id === node.id);
                        if (onOpenNode && source) onOpenNode(source);
                        else onOpenLedger(node.label);
                        return;
                      }
                      if (moveFocus(node.id, event.key)) event.preventDefault();
                    }}
                  >
                    <rect
                      x={x0 - 6}
                      y={hitY}
                      width={hitWidth}
                      height={hitHeight}
                      fill="transparent"
                      aria-hidden="true"
                    />
                    <rect
                      x={x0}
                      y={y0}
                      width={Math.max(4, x1 - x0)}
                      height={Math.max(3, y1 - y0)}
                      rx={2}
                      fill={kindColor[node.kind] ?? "var(--cat-8)"}
                      opacity={focus && focus !== node.id ? 0.55 : 1}
                    />
                    <text
                      x={lastColumn ? x0 - 8 : x1 + 8}
                      y={(y0 + y1) / 2 + 4}
                      textAnchor={lastColumn ? "end" : "start"}
                      fontSize={10.5}
                      fill="var(--text-secondary)"
                      stroke="var(--bg-panel)"
                      strokeWidth={3}
                      strokeLinejoin="round"
                      style={{ fontFamily: "var(--font-sans)", paintOrder: "stroke" }}
                    >
                      {label}
                    </text>
                    <title>{`${node.label} · ${privacy ? tr("importo nascosto") : formatMoney(node.amount, data.total_income.currency)}`}</title>
                  </g>
                );
              })}
            </g>
            <g>
              <text x={0} y={HEIGHT - 1} fontSize={10} fill="var(--text-muted)">
                {privacy
                  ? tr("Scala: importi nascosti")
                  : tr("Scala: {amount} di entrate", {
                      amount: formatMoney(total, data.total_income.currency),
                    })}
              </text>
            </g>
          </svg>
        )}
      </div>
    </div>
  );
}
