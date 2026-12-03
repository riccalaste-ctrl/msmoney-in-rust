import { describe, expect, test } from "bun:test";
import { sankeyNodeOrder } from "./sankey-layout";

const nodes = [
  { id: "entrate", kind: "income_hub", amount: 266500 },
  { id: "gruppo:essenziali", kind: "group", amount: 199232 },
  { id: "cat:casa", kind: "category", amount: 139612 },
  { id: "cat:spesa", kind: "category", amount: 35120 },
  { id: "cat:bollette", kind: "category", amount: 18500 },
  { id: "cat:trasporti", kind: "category", amount: 3500 },
  { id: "cat:salute", kind: "category", amount: 2500 },
  { id: "gruppo:variabili", kind: "group", amount: 52200 },
  { id: "cat:viaggi", kind: "category", amount: 42000 },
  { id: "cat:ristoranti", kind: "category", amount: 6300 },
  { id: "cat:svago", kind: "category", amount: 3900 },
  { id: "gruppo:risparmio", kind: "savings", amount: 15068 },
];

const links = [
  { source: "entrate", target: "gruppo:essenziali" },
  { source: "entrate", target: "gruppo:variabili" },
  { source: "entrate", target: "gruppo:risparmio" },
  { source: "gruppo:essenziali", target: "cat:casa" },
  { source: "gruppo:essenziali", target: "cat:spesa" },
  { source: "gruppo:essenziali", target: "cat:bollette" },
  { source: "gruppo:essenziali", target: "cat:trasporti" },
  { source: "gruppo:essenziali", target: "cat:salute" },
  { source: "gruppo:variabili", target: "cat:viaggi" },
  { source: "gruppo:variabili", target: "cat:ristoranti" },
  { source: "gruppo:variabili", target: "cat:svago" },
];

describe("ordinamento dei nodi del Sankey", () => {
  test("le categorie di un gruppo restano contigue e ordinate per importo", () => {
    const order = sankeyNodeOrder(nodes, links);
    const categories = nodes
      .filter((node) => node.kind === "category")
      .sort((a, b) => (order.get(a.id) ?? 0) - (order.get(b.id) ?? 0))
      .map((node) => node.id);

    expect(categories).toEqual([
      "cat:casa",
      "cat:spesa",
      "cat:bollette",
      "cat:trasporti",
      "cat:salute",
      "cat:viaggi",
      "cat:ristoranti",
      "cat:svago",
    ]);
  });

  test("i gruppi sono ordinati per importo e il risparmio resta separato in cima", () => {
    const order = sankeyNodeOrder(nodes, links);
    const categoryOrders = nodes
      .filter((node) => node.kind === "category")
      .map((node) => order.get(node.id) ?? 0);

    expect(order.get("gruppo:essenziali")).toBeLessThan(order.get("gruppo:variabili") ?? 0);
    expect(order.get("gruppo:risparmio") ?? 0).toBeLessThan(Math.min(...categoryOrders));
  });

  test("un nodo senza gruppo mantiene un ordine stabile di fallback", () => {
    const order = sankeyNodeOrder(nodes, links);
    expect(order.get("entrate")).toBeGreaterThanOrEqual(1000);
  });
});
