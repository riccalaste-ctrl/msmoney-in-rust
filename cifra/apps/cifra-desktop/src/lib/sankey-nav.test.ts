import { describe, expect, test } from "bun:test";
import { layoutOrder, nextNodeId, type NavNode } from "./sankey-nav";

const nodes: NavNode[] = [
  { id: "a", x0: 0, y0: 0, y1: 20 },
  { id: "b", x0: 0, y0: 30, y1: 50 },
  { id: "c", x0: 100, y0: 0, y1: 40 },
  { id: "d", x0: 200, y0: 0, y1: 60 },
  { id: "e", x0: 200, y0: 80, y1: 100 },
];

describe("navigazione da tastiera del Sankey", () => {
  test("le frecce destra e sinistra cambiano colonna", () => {
    expect(nextNodeId(nodes, "a", "ArrowRight")).toBe("c");
    expect(nextNodeId(nodes, "c", "ArrowRight")).toBe("d");
    expect(nextNodeId(nodes, "d", "ArrowLeft")).toBe("c");
    expect(nextNodeId(nodes, "c", "ArrowLeft")).toBe("a");
  });

  test("su e giù restano nella stessa colonna", () => {
    expect(nextNodeId(nodes, "a", "ArrowDown")).toBe("b");
    expect(nextNodeId(nodes, "b", "ArrowUp")).toBe("a");
    expect(nextNodeId(nodes, "a", "ArrowUp")).toBeNull();
    expect(nextNodeId(nodes, "d", "ArrowDown")).toBe("e");
  });

  test("Home ed End vanno al primo e all'ultimo nodo", () => {
    expect(nextNodeId(nodes, "c", "Home")).toBe("a");
    expect(nextNodeId(nodes, "c", "End")).toBe("e");
  });

  test("senza fuoco le frecce entrano nell'ordine di lettura", () => {
    expect(nextNodeId(nodes, null, "ArrowRight")).toBe("a");
    expect(nextNodeId(nodes, null, "ArrowUp")).toBe("e");
    expect(nextNodeId([], null, "ArrowRight")).toBeNull();
  });

  test("ignora i tasti che non sono di navigazione", () => {
    expect(nextNodeId(nodes, "a", "Tab")).toBeNull();
    expect(nextNodeId(nodes, "a", "Enter")).toBeNull();
  });
});

describe("ordine di lettura del Sankey", () => {
  test("segue le colonne e poi l'altezza, senza mutare l'array", () => {
    const shuffled = [nodes[3], nodes[1], nodes[2], nodes[0], nodes[4]];
    expect(layoutOrder(shuffled).map((node) => node.id)).toEqual(["a", "b", "c", "d", "e"]);
    expect(shuffled.map((node) => node.id)).toEqual(["d", "b", "c", "a", "e"]);
  });
});
