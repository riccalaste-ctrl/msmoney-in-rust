import raw from "../demo/demo.json";
import type { DemoBundle } from "../bindings/DemoBundle";

/**
 * Dati calcolati da `cargo run -p cifra-api --bin demo-export`.
 * Il front-end non fa aritmetica finanziaria: mostra solo questi valori.
 */
export const demo = raw as unknown as DemoBundle;
