// Ponte di memoria per la PWA.
//
// L'app installa `globalThis.cifraStorage` con quattro funzioni sincrone
// (IndexedDB sincrono non esiste: il worker le prepara e le espone come
// semplici mappe in memoria, poi le scrive su disco in modo asincrono).
// Senza `cifraStorage` i byte restano in una Map: serve ai test e alla prima
// apertura prima che il worker sia pronto.

const fallback = new Map();

function host() {
  return globalThis.cifraStorage ?? null;
}

export function cifraStorageRead(key) {
  const storage = host();
  if (storage) return storage.read(key) ?? undefined;
  return fallback.get(key);
}

export function cifraStorageWrite(key, bytes) {
  try {
    const storage = host();
    if (storage) storage.write(key, bytes);
    else fallback.set(key, bytes);
  } catch (error) {
    return String(error?.message ?? error);
  }
  return undefined;
}

export function cifraStorageExists(key) {
  const storage = host();
  if (storage) return Boolean(storage.exists(key));
  return fallback.has(key);
}

export function cifraStorageRemove(key) {
  try {
    const storage = host();
    if (storage) storage.remove(key);
    else fallback.delete(key);
  } catch (error) {
    return String(error?.message ?? error);
  }
  return undefined;
}

export function cifraStorageRename(from, to) {
  try {
    const storage = host();
    if (storage) {
      storage.rename(from, to);
      return;
    }
    const bytes = fallback.get(from);
    if (bytes === undefined) throw new Error(`chiave assente: ${from}`);
    fallback.delete(from);
    fallback.set(to, bytes);
  } catch (error) {
    return String(error?.message ?? error);
  }
  return undefined;
}
