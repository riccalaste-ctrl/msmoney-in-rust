// Link del QR di pairing: `cifra://pair?host=…&port=…&code=…&key=…&ttl=…`.
//
// Contiene solo l'indirizzo locale e le chiavi di sessione: mai password,
// archivio o dati delle transazioni. La chiave di sessione (32 caratteri
// esadecimali, 128 bit) sta solo nel QR; il codice a 6 cifre serve a chi
// preferisce inserirlo a mano.

export interface PairingLink {
  host: string;
  port: number;
  code: string;
  /** Chiave di sessione dal QR; vuota se il link è stato scritto a mano. */
  key: string;
  ttl: number;
}

export interface PairingOfferLike {
  host: string;
  port: number;
  code: string;
  key?: string;
  ttl_seconds?: number;
}

const KEY_PATTERN = /^[0-9a-f]{32}$/i;
const HOST_PATTERN = /^[A-Za-z0-9.\-:[\]]+$/;
const PREFIX = "cifra://pair?";

function validHost(host: string): boolean {
  return host.length > 0 && host.length <= 255 && HOST_PATTERN.test(host);
}

/** Costruisce il testo del QR a partire dall'offerta del mittente. */
export function pairingLink(offer: PairingOfferLike): string {
  const params = new URLSearchParams();
  params.set("host", offer.host);
  params.set("port", String(offer.port));
  params.set("code", offer.code);
  if (offer.key && KEY_PATTERN.test(offer.key)) {
    params.set("key", offer.key.toLowerCase());
  }
  params.set("ttl", String(offer.ttl_seconds ?? 180));
  return `${PREFIX}${params.toString()}`;
}

/** Legge un link incollato dal QR. Restituisce `null` se non è valido. */
export function parsePairingLink(text: string): PairingLink | null {
  const trimmed = text.trim();
  if (!trimmed.startsWith(PREFIX)) return null;
  let params: URLSearchParams;
  try {
    params = new URLSearchParams(trimmed.slice(PREFIX.length));
  } catch {
    return null;
  }
  const host = (params.get("host") ?? "").trim();
  const portText = (params.get("port") ?? "").trim();
  const code = (params.get("code") ?? "").trim();
  const key = (params.get("key") ?? "").trim().toLowerCase();
  const ttlText = (params.get("ttl") ?? "180").trim();
  if (!validHost(host)) return null;
  if (!/^\d+$/.test(portText)) return null;
  const port = Number(portText);
  if (!Number.isInteger(port) || port < 1 || port > 65535) return null;
  if (!/^\d{6}$/.test(code)) return null;
  if (key !== "" && !KEY_PATTERN.test(key)) return null;
  if (!/^\d+$/.test(ttlText)) return null;
  const ttl = Number(ttlText);
  if (!Number.isInteger(ttl) || ttl < 1 || ttl > 3600) return null;
  return { host, port, code, key, ttl };
}
