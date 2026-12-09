import { Fragment, useEffect, useLayoutEffect, useMemo, useRef, useState } from "react";
import type { KeyboardEvent, UIEvent } from "react";
import type { ScreenProps } from "../App";
import type {
  DemoBundle,
  LedgerRowDto,
  LedgerSelectionDto,
  ReconciliationDto,
  ReconciliationRowDto,
  SavedLedgerFilterDto,
  TransactionSplitInput,
} from "../bindings.specta";
import { Card } from "../components/Card";
import { Registro } from "../components/EditorialTemplates";
import { Icon } from "../components/Icons";
import { Money } from "../components/Money";
import {
  addTransaction,
  deleteLedgerFilter,
  ledgerSelection,
  loadLedgerFilters,
  loadReconciliation,
  parseAmountInput,
  redoTransaction,
  saveLedgerFilter,
  undoTransaction,
  updateReconciliation,
  updateTransaction,
} from "../lib/backend";
import { formatDate, formatMonthYear, formatNumber } from "../lib/format";
import { isDesktop } from "../lib/tauri";
import { it, tr } from "../lib/i18n";

function amountText(minor: number): string {
  return formatNumber(minor / 100, undefined, 2);
}

function amountInput(minor: number): string {
  return (minor / 100).toFixed(2).replace(".", ",");
}

function parseAmount(text: string): number | null | undefined {
  const trimmed = text.trim().replace(/\s/g, "");
  if (!trimmed) return null;
  let normalized = trimmed;
  if (normalized.includes(",")) {
    normalized = normalized.replace(/\./g, "").replace(",", ".");
  } else if ((normalized.match(/\./g) ?? []).length > 1) {
    normalized = normalized.replace(/\./g, "");
  }
  if (!/^-?\d+(\.\d{1,2})?$/.test(normalized)) return undefined;
  const value = Number(normalized);
  return Number.isFinite(value) ? Math.round(value * 100) : undefined;
}

/** Le espressioni sono calcolate dal motore Rust: qui non c'è aritmetica. */
async function resolveAmount(text: string, currency: string): Promise<number | null | undefined> {
  if (!text.trim().startsWith("=")) return parseAmount(text);
  try {
    return (await parseAmountInput({ text, currency })).minor;
  } catch {
    return undefined;
  }
}

interface SplitValues {
  category: string;
  amount: string;
}

interface EditValues {
  id: string;
  date: string;
  payee: string;
  category: string;
  memo: string;
  account: string;
  amount: string;
  splits: SplitValues[];
}

const DRAFT_ID = "__new__";

function valuesFor(row: LedgerRowDto): EditValues {
  return {
    id: row.id,
    date: row.date,
    payee: row.payee,
    category: row.category,
    memo: row.memo,
    account: row.account,
    amount: amountInput(row.amount.minor),
    splits:
      (row.splits ?? []).length > 1
        ? (row.splits ?? []).map((split) => ({
            category: split.category,
            amount: amountInput(split.amount.minor),
          }))
        : [],
  };
}

function findRow(bundle: DemoBundle, id: string): LedgerRowDto | null {
  for (const period of bundle.periods) {
    const row = period.ledger.find((entry) => entry.id === id);
    if (row) return row;
  }
  return null;
}

function normalizeName(value: string): string {
  return value.trim().toLocaleLowerCase("it");
}

/** I campi data HTML vogliono ISO; il periodo usa il formato italiano. */
function isoDate(text: string): string {
  const match = /^(\d{2})\/(\d{2})\/(\d{4})$/.exec(text);
  return match ? `${match[3]}-${match[2]}-${match[1]}` : text;
}

export function Ledger({
  bundle,
  period,
  privacy,
  density,
  query,
  onQuery,
  onBundle,
  live = true,
}: ScreenProps & { query: string; onQuery: (value: string) => void; live?: boolean }) {
  const [kind, setKind] = useState<"all" | "expense" | "income">("all");
  const [filterAccount, setFilterAccount] = useState("");
  const [filterCategory, setFilterCategory] = useState("");
  const [filterPayee, setFilterPayee] = useState("");
  const [filterStatus, setFilterStatus] = useState("");
  const [filterFrom, setFilterFrom] = useState("");
  const [filterTo, setFilterTo] = useState("");
  const [savedFilters, setSavedFilters] = useState<SavedLedgerFilterDto[]>([]);
  const [savedFilterId, setSavedFilterId] = useState("");
  const [filterName, setFilterName] = useState("");
  const [filterMessage, setFilterMessage] = useState<{
    kind: "ok" | "error";
    text: string;
  } | null>(null);
  const [filterBusy, setFilterBusy] = useState(false);
  const [selected, setSelected] = useState<string | null>(null);
  // La selezione è per posting: un trasferimento ha due righe con lo stesso id.
  const [selection, setSelection] = useState<string[]>([]);
  const [selectionAnchor, setSelectionAnchor] = useState<string | null>(null);
  const [selectionSummary, setSelectionSummary] = useState<LedgerSelectionDto | null>(null);
  const [selectionError, setSelectionError] = useState<string | null>(null);
  const [cursor, setCursor] = useState(0);
  const [column, setColumn] = useState(1);
  const [editing, setEditing] = useState<EditValues | null>(null);
  const [draft, setDraft] = useState<EditValues | null>(null);
  const [saving, setSaving] = useState(false);
  const [actionMessage, setActionMessage] = useState<{
    kind: "ok" | "error";
    text: string;
  } | null>(null);
  const [windowStart, setWindowStart] = useState(0);
  const [viewport, setViewport] = useState(480);
  const [reconcileOpen, setReconcileOpen] = useState(false);
  const [reconcileAccount, setReconcileAccount] = useState(() => {
    const preferred = bundle.accounts.find((account) => account.name === "Conto corrente");
    return preferred?.id ?? bundle.accounts.find((account) => account.kind === "asset")?.id ?? "";
  });
  const [statement, setStatement] = useState("");
  const [reconciliation, setReconciliation] = useState<ReconciliationDto | null>(null);
  const [statusOverrides, setStatusOverrides] = useState<Record<string, string>>({});
  const [reconcileBusy, setReconcileBusy] = useState(false);
  const [reconcileError, setReconcileError] = useState<string | null>(null);
  const listRef = useRef<HTMLDivElement>(null);
  const editInputRef = useRef<HTMLInputElement>(null);

  const rowHeight = density === "compact" ? 28 : 36;
  // La finestra è molto più grande del viewport: lo scroll normale non fa
  // render React, si sposta solo quando il viewport si avvicina al bordo.
  const windowSize = 1200;
  const edgeBuffer = 120;

  const reconcileAccounts = bundle.accounts.filter(
    (account) => account.kind === "asset" || account.kind === "liability",
  );

  const editableAccounts = bundle.accounts.filter(
    (account) => account.kind === "asset" || account.kind === "liability",
  );

  const payees = useMemo(
    () =>
      Array.from(
        new Set(
          bundle.periods
            .flatMap((item) => item.ledger.map((row) => row.payee))
            .filter(Boolean),
        ),
      ).sort((left, right) => left.localeCompare(right, "it")),
    [bundle.periods],
  );

  const categoryUsage = useMemo(() => {
    const counts = new Map<string, number>();
    for (const item of bundle.periods) {
      for (const row of item.ledger) {
        for (const name of [row.category, ...(row.splits ?? []).map((split) => split.category)]) {
          if (!name || name === "—") continue;
          counts.set(name, (counts.get(name) ?? 0) + 1);
        }
      }
    }
    return counts;
  }, [bundle.periods]);

  const categoryOptions = useMemo(() => {
    const names = new Set(bundle.categories.map((category) => category.name));
    for (const name of categoryUsage.keys()) names.add(name);
    return [...names].sort(
      (left, right) =>
        (categoryUsage.get(right) ?? 0) - (categoryUsage.get(left) ?? 0) ||
        left.localeCompare(right, "it"),
    );
  }, [bundle.categories, categoryUsage]);

  // I filtri salvati possono riferirsi a conti o beneficiari assenti dal
  // periodo corrente: le opzioni restano quelle dell'intero archivio.
  const filterAccounts = useMemo(
    () => bundle.accounts.map((account) => account.name).sort((a, b) => a.localeCompare(b, "it")),
    [bundle.accounts],
  );

  useEffect(() => {
    let mounted = true;
    void loadLedgerFilters()
      .then((filters) => {
        if (mounted) setSavedFilters(filters);
      })
      .catch(() => {
        // La preview statica non ha un archivio: i filtri restano vuoti.
      });
    return () => {
      mounted = false;
    };
  }, []);

  const applyReconciliation = (data: ReconciliationDto) => {
    setReconciliation(data);
    setStatement(amountText(data.statement.minor));
    setStatusOverrides((current) => {
      const next = { ...current };
      for (const row of data.rows) next[row.posting_id] = row.status;
      return next;
    });
  };

  const fetchReconciliation = async (accountId: string, statementMinor: number | null) => {
    setReconcileBusy(true);
    setReconcileError(null);
    try {
      applyReconciliation(
        await loadReconciliation({
          account_id: accountId,
          start: period.start,
          end: period.end,
          statement_minor: statementMinor,
        }),
      );
    } catch (error) {
      setReconcileError(error instanceof Error ? error.message : it.ledger.reconcileError);
    } finally {
      setReconcileBusy(false);
    }
  };

  const openReconciliation = () => {
    setReconcileOpen(true);
    setReconciliation(null);
    if (reconcileAccount) void fetchReconciliation(reconcileAccount, null);
  };

  const changeReconcileAccount = (accountId: string) => {
    setReconcileAccount(accountId);
    void fetchReconciliation(accountId, null);
  };

  const refreshReconciliation = () => {
    const minor = parseAmount(statement);
    if (minor === undefined) {
      setReconcileError(tr("Importo non valido: usa per esempio 9.363,44."));
      return;
    }
    void fetchReconciliation(reconcileAccount, minor);
  };

  const setRowsReconciled = async (rows: ReconciliationRowDto[], reconciled: boolean) => {
    if (!reconciliation || rows.length === 0) return;
    const minor = parseAmount(statement);
    if (minor === undefined) {
      setReconcileError(tr("Importo non valido: usa per esempio 9.363,44."));
      return;
    }
    setReconcileBusy(true);
    setReconcileError(null);
    try {
      applyReconciliation(
        await updateReconciliation({
          account_id: reconciliation.account_id,
          start: reconciliation.start,
          end: reconciliation.end,
          statement_minor: minor,
          entry_ids: rows.map((row) => row.id),
          reconciled,
        }),
      );
    } catch (error) {
      setReconcileError(error instanceof Error ? error.message : it.ledger.reconcileError);
    } finally {
      setReconcileBusy(false);
    }
  };

  const rows = useMemo(() => {
    const needle = query.toLowerCase().trim();
    return period.ledger.filter((row) => {
      // I conti tecnici di conversione non sono movimenti dell'utente.
      if (row.kind === "equity") return false;
      if (kind === "expense" && row.amount.minor >= 0) return false;
      if (kind === "income" && row.amount.minor <= 0) return false;
      if (filterAccount && row.account !== filterAccount) return false;
      if (filterPayee && row.payee !== filterPayee) return false;
      if (filterStatus && row.status !== filterStatus) return false;
      if (filterFrom && row.date < filterFrom) return false;
      if (filterTo && row.date > filterTo) return false;
      const categories = [row.category, ...(row.splits ?? []).map((split) => split.category)];
      if (filterCategory && !categories.includes(filterCategory)) return false;
      if (!needle) return true;
      return `${row.memo} ${categories.join(" ")} ${row.payee} ${row.account}`
        .toLowerCase()
        .includes(needle);
    });
  }, [
    period.ledger,
    query,
    kind,
    filterAccount,
    filterCategory,
    filterPayee,
    filterStatus,
    filterFrom,
    filterTo,
  ]);

  useEffect(() => {
    setCursor(0);
    setSelected(null);
    setEditing(null);
    setDraft(null);
    setWindowStart(0);
    if (listRef.current) listRef.current.scrollTop = 0;
  }, [query, kind, filterAccount, filterCategory, filterPayee, filterStatus, filterFrom, filterTo, period.start]);

  useEffect(() => {
    if (cursor >= rows.length) setCursor(Math.max(0, rows.length - 1));
  }, [rows.length, cursor]);

  useEffect(() => {
    if (editing && !findRow(bundle, editing.id)) setEditing(null);
  }, [bundle, editing]);

  useLayoutEffect(() => {
    const element = listRef.current;
    if (!element) return;
    const update = () => setViewport(element.clientHeight || 480);
    update();
    const observer = new ResizeObserver(update);
    observer.observe(element);
    return () => observer.disconnect();
  }, []);

  useEffect(() => {
    const element = listRef.current;
    if (!element) return;
    const top = cursor * rowHeight;
    if (top < element.scrollTop) {
      element.scrollTo({ top });
    } else if (top + rowHeight > element.scrollTop + element.clientHeight) {
      element.scrollTo({ top: top - element.clientHeight + rowHeight });
    }
  }, [cursor, rowHeight]);

  useEffect(() => {
    if (editing || draft) editInputRef.current?.focus();
  }, [editing?.id, draft?.id]);

  const active = rows[cursor] ?? null;
  const start = Math.min(windowStart, Math.max(0, rows.length - windowSize));
  const end = Math.min(rows.length, start + windowSize);
  const visibleRows = rows.slice(start, end);
  const pageSize = Math.max(1, Math.floor(viewport / rowHeight) - 1);

  const onScroll = (event: UIEvent<HTMLDivElement>) => {
    const top = event.currentTarget.scrollTop;
    const first = Math.floor(top / rowHeight);
    const last = Math.ceil((top + event.currentTarget.clientHeight) / rowHeight);
    if (first < start + edgeBuffer || last > end - edgeBuffer) {
      setWindowStart(Math.max(0, Math.min(rows.length - 1, first - edgeBuffer)));
    }
  };

  const moveCursor = (next: number) => {
    setCursor(Math.max(0, Math.min(rows.length - 1, next)));
  };

  const findCategory = (name: string) =>
    bundle.categories.find((category) => normalizeName(category.name) === normalizeName(name));

  const resolveSplits = async (
    values: EditValues,
    total: number,
    currency: string,
  ): Promise<{ payload: TransactionSplitInput[] } | { error: string }> => {
    if (values.splits.length === 0) return { payload: [] };
    if (values.splits.length < 2) return { error: it.ledger.splitMin };
    let sum = 0;
    const payload: TransactionSplitInput[] = [];
    for (const split of values.splits) {
      const category = findCategory(split.category);
      if (!category) return { error: `${it.ledger.categoryUnknown}: ${split.category || "—"}` };
      const amount = await resolveAmount(split.amount, currency);
      if (amount === null || amount === undefined || amount === 0) {
        return { error: it.ledger.splitInvalid };
      }
      sum += amount;
      payload.push({ category_id: category.id, amount_minor: amount });
    }
    if (sum !== total) return { error: it.ledger.splitMismatch };
    return { payload };
  };

  const applySavedFilter = (id: string) => {
    setSavedFilterId(id);
    const filter = savedFilters.find((item) => item.id === id);
    if (!filter) return;
    setFilterName(filter.name);
    setKind(filter.kind as "all" | "expense" | "income");
    setFilterAccount(filter.account);
    setFilterCategory(filter.category);
    setFilterPayee(filter.payee);
    setFilterStatus(filter.status);
    setFilterFrom(filter.from);
    setFilterTo(filter.to);
    onQuery(filter.search);
    setFilterMessage(null);
  };

  const saveCurrentFilter = async () => {
    if (filterBusy) return;
    if (!filterName.trim()) {
      setFilterMessage({ kind: "error", text: it.ledger.filterNameRequired });
      return;
    }
    setFilterBusy(true);
    setFilterMessage(null);
    try {
      const filters = await saveLedgerFilter({
        id: savedFilterId || null,
        name: filterName,
        kind,
        search: query,
        account: filterAccount,
        category: filterCategory,
        payee: filterPayee,
        status: filterStatus,
        from: filterFrom,
        to: filterTo,
      });
      setSavedFilters(filters);
      const saved = filters.find((item) => normalizeName(item.name) === normalizeName(filterName));
      if (saved) setSavedFilterId(saved.id);
      setFilterMessage({ kind: "ok", text: it.ledger.filterSaved });
    } catch (error) {
      setFilterMessage({
        kind: "error",
        text: `${it.ledger.filterSaveError}: ${
          error instanceof Error ? error.message : it.ledger.editUnavailable
        }`,
      });
    } finally {
      setFilterBusy(false);
    }
  };

  const removeSavedFilter = async () => {
    if (!savedFilterId || filterBusy) return;
    setFilterBusy(true);
    setFilterMessage(null);
    try {
      setSavedFilters(await deleteLedgerFilter(savedFilterId));
      setSavedFilterId("");
      setFilterName("");
      setFilterMessage({ kind: "ok", text: it.ledger.filterDeleted });
    } catch (error) {
      setFilterMessage({
        kind: "error",
        text: `${it.ledger.filterSaveError}: ${
          error instanceof Error ? error.message : it.ledger.editUnavailable
        }`,
      });
    } finally {
      setFilterBusy(false);
    }
  };

  const newFilter = () => {
    setSavedFilterId("");
    setFilterName("");
    setFilterMessage(null);
  };

  const startEdit = (row: LedgerRowDto) => {
    // Senza archivio vivo (bundle statico demo) gli ID non esistono nel motore:
    // aprire una modifica manderebbe un salvataggio destinato a `not_found`.
    if (!live) return;
    setSelected(null);
    setDraft(null);
    setActionMessage(null);
    setEditing(valuesFor(row));
  };

  const startNew = (source: DemoBundle = bundle) => {
    // Vedi `startEdit`: una riga nuova su dati demo non è salvabile.
    if (!live) return;
    const account =
      editableAccounts.find((item) => item.name === "Conto corrente") ??
      editableAccounts.find((item) => item.kind === "asset") ??
      editableAccounts[0];
    const category =
      source.categories.find((item) => item.kind === "expense") ?? source.categories[0];
    if (!account || !category) {
      setActionMessage({ kind: "error", text: it.ledger.editUnavailable });
      return;
    }
    setEditing(null);
    setActionMessage(null);
    setDraft({
      id: DRAFT_ID,
      date: isoDate(period.end),
      payee: "",
      category: category.name,
      memo: "",
      account: account.name,
      amount: "",
      splits: [],
    });
    if (listRef.current) listRef.current.scrollTop = 0;
    setWindowStart(0);
  };

  const saveDraft = async () => {
    if (!draft || saving) return;
    const account = editableAccounts.find((item) => item.name === draft.account);
    if (!account) {
      setActionMessage({ kind: "error", text: it.ledger.editUnavailable });
      return;
    }
    const category = findCategory(draft.category);
    const amount = await resolveAmount(draft.amount, account.currency);
    if (amount === null || amount === undefined || amount === 0) {
      setActionMessage({ kind: "error", text: it.ledger.invalidAmount });
      return;
    }
    const splitResult = await resolveSplits(draft, amount, account.currency);
    if ("error" in splitResult) {
      setActionMessage({ kind: "error", text: splitResult.error });
      return;
    }
    if (!category && splitResult.payload.length === 0) {
      setActionMessage({ kind: "error", text: it.ledger.categoryUnknown });
      return;
    }
    setSaving(true);
    setActionMessage(null);
    try {
      const next = await addTransaction({
        date: draft.date,
        amount_minor: amount,
        account_id: account.id,
        category_id: category?.id ?? splitResult.payload[0]!.category_id,
        memo: draft.memo,
        payee: draft.payee,
        splits: splitResult.payload,
      });
      onBundle(next);
      setDraft(null);
      setCursor(0);
      setActionMessage({ kind: "ok", text: it.ledger.created });
    } catch (error) {
      setActionMessage({
        kind: "error",
        text: `${it.ledger.saveError}: ${error instanceof Error ? error.message : it.ledger.editUnavailable}`,
      });
    } finally {
      setSaving(false);
    }
  };

  const saveEdit = async (startAnother = false, moveDown = false) => {
    if (!editing || saving) return;
    const account = editableAccounts.find((item) => item.name === editing.account);
    if (!account) {
      setActionMessage({ kind: "error", text: it.ledger.editUnavailable });
      return;
    }
    const category = findCategory(editing.category);
    const amount = await resolveAmount(editing.amount, account.currency);
    if (amount === null || amount === undefined || amount === 0) {
      setActionMessage({ kind: "error", text: it.ledger.invalidAmount });
      return;
    }
    const splitResult = await resolveSplits(editing, amount, account.currency);
    if ("error" in splitResult) {
      setActionMessage({ kind: "error", text: splitResult.error });
      return;
    }
    if (!category && splitResult.payload.length === 0) {
      setActionMessage({ kind: "error", text: it.ledger.categoryUnknown });
      return;
    }
    setSaving(true);
    setActionMessage(null);
    try {
      const next = await updateTransaction({
        id: editing.id,
        date: editing.date,
        amount_minor: amount,
        account_id: account.id,
        category_id: category?.id ?? splitResult.payload[0]!.category_id,
        memo: editing.memo,
        payee: editing.payee,
        splits: splitResult.payload,
      });
      const updated = findRow(next, editing.id);
      onBundle(next);
      setEditing(null);
      setActionMessage({ kind: "ok", text: it.ledger.updated });
      if (updated) {
        const updatedRows = next.periods.find((item) => item.start === period.start)?.ledger ?? [];
        const index = updatedRows.findIndex((row) => row.id === updated.id);
        if (index >= 0) {
          setCursor(moveDown ? Math.min(updatedRows.length - 1, index + 1) : index);
        }
      }
      if (startAnother) startNew(next);
    } catch (error) {
      setActionMessage({
        kind: "error",
        text: `${it.ledger.saveError}: ${error instanceof Error ? error.message : it.ledger.editUnavailable}`,
      });
    } finally {
      setSaving(false);
    }
  };

  const duplicate = async () => {
    if (!active || saving) return;
    const account = editableAccounts.find((item) => item.name === active.account);
    const category = findCategory(active.category);
    const activeSplits = (active.splits ?? []).length > 1 ? active.splits ?? [] : [];
    const splits: TransactionSplitInput[] = [];
    for (const split of activeSplits) {
      const splitCategory = findCategory(split.category);
      if (!splitCategory) {
        setActionMessage({ kind: "error", text: it.ledger.categoryUnknown });
        return;
      }
      splits.push({ category_id: splitCategory.id, amount_minor: split.amount.minor });
    }
    if (!account || (!category && splits.length === 0)) {
      setActionMessage({ kind: "error", text: it.ledger.editUnavailable });
      return;
    }
    setSaving(true);
    setActionMessage(null);
    try {
      const next = await addTransaction({
        date: active.date,
        amount_minor: active.amount.minor,
        account_id: account.id,
        category_id: category?.id ?? splits[0]!.category_id,
        memo: active.memo,
        payee: active.payee,
        splits,
      });
      onBundle(next);
      setActionMessage({ kind: "ok", text: it.ledger.duplicate });
    } catch (error) {
      setActionMessage({
        kind: "error",
        text: `${it.ledger.saveError}: ${error instanceof Error ? error.message : it.ledger.editUnavailable}`,
      });
    } finally {
      setSaving(false);
    }
  };

  const runHistory = async (direction: "undo" | "redo") => {
    if (saving) return;
    setSaving(true);
    setActionMessage(null);
    try {
      const result =
        direction === "undo" ? await undoTransaction() : await redoTransaction();
      if (!result.applied) {
        setActionMessage({ kind: "ok", text: it.ledger.historyEmpty });
        return;
      }
      onBundle(result.bundle);
      setEditing(null);
      setDraft(null);
      setSelected(null);
      setActionMessage({
        kind: "ok",
        text: direction === "undo" ? it.ledger.undone : it.ledger.redone,
      });
    } catch (error) {
      setActionMessage({
        kind: "error",
        text: `${it.ledger.saveError}: ${error instanceof Error ? error.message : it.ledger.editUnavailable}`,
      });
    } finally {
      setSaving(false);
    }
  };

  const selectedPostings = useMemo(() => new Set(selection), [selection]);

  const applySelection = (
    postingId: string,
    index: number,
    mode: "set" | "add" | "range",
  ) => {
    if (mode === "set") {
      setSelection([postingId]);
      setSelectionAnchor(postingId);
      return;
    }
    if (mode === "add") {
      setSelection((current) =>
        current.includes(postingId)
          ? current.filter((id) => id !== postingId)
          : [...current, postingId],
      );
      setSelectionAnchor(postingId);
      return;
    }
    const anchorIndex = rows.findIndex(
      (row) => row.posting_id === (selectionAnchor ?? postingId),
    );
    const from = anchorIndex < 0 ? index : anchorIndex;
    const [lo, hi] = from <= index ? [from, index] : [index, from];
    setSelection(rows.slice(lo, hi + 1).map((row) => row.posting_id));
  };

  const extendSelection = (index: number) => {
    const row = rows[index];
    if (!row) return;
    applySelection(row.posting_id, index, "range");
  };

  // Cambiando periodo o filtri cambiano le righe: la selezione non può
  // restare appesa a posting che non esistono più nell'archivio mostrato.
  useEffect(() => {
    const available = new Set(rows.map((row) => row.posting_id));
    setSelection((current) => {
      const kept = current.filter((id) => available.has(id));
      return kept.length === current.length ? current : kept;
    });
  }, [rows]);

  // La somma la calcola il motore: qui non si somma nulla, si mostra il testo
  // che torna dal comando `ledger_selection`.
  useEffect(() => {
    if (selection.length === 0) {
      setSelectionSummary(null);
      setSelectionError(null);
      return;
    }
    let cancelled = false;
    void ledgerSelection({ posting_ids: selection })
      .then((summary) => {
        if (cancelled) return;
        setSelectionSummary(summary);
        setSelectionError(null);
      })
      .catch((error: unknown) => {
        if (cancelled) return;
        setSelectionSummary(null);
        setSelectionError(error instanceof Error ? error.message : String(error));
      });
    return () => {
      cancelled = true;
    };
  }, [selection]);

  const onGridKeyDown = (event: KeyboardEvent<HTMLDivElement>) => {
    if (event.target !== event.currentTarget) return;
    if (draft) {
      if (event.key === "Escape") {
        event.preventDefault();
        setDraft(null);
      }
      if (event.key === "Enter") {
        event.preventDefault();
        void saveDraft();
      }
      return;
    }
    if (editing) return;
    if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === "z") {
      event.preventDefault();
      void runHistory("undo");
      return;
    }
    if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === "y") {
      event.preventDefault();
      void runHistory("redo");
      return;
    }
    if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === "d") {
      event.preventDefault();
      void duplicate();
      return;
    }
    if (event.key === "ArrowDown") {
      event.preventDefault();
      if (event.shiftKey && active) extendSelection(cursor + 1);
      moveCursor(cursor + 1);
    } else if (event.key === "ArrowUp") {
      event.preventDefault();
      if (event.shiftKey && active) extendSelection(cursor - 1);
      moveCursor(cursor - 1);
    } else if (event.key === " " && active) {
      event.preventDefault();
      applySelection(active.posting_id, cursor, event.shiftKey ? "range" : "add");
    } else if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === "a") {
      event.preventDefault();
      setSelection(rows.map((row) => row.posting_id));
      setSelectionAnchor(rows[0]?.posting_id ?? null);
    } else if (event.key === "ArrowRight") {
      event.preventDefault();
      setColumn((value) => Math.min(5, value + 1));
    } else if (event.key === "ArrowLeft") {
      event.preventDefault();
      setColumn((value) => Math.max(0, value - 1));
    } else if (event.key === "Home") {
      event.preventDefault();
      moveCursor(0);
    } else if (event.key === "End") {
      event.preventDefault();
      moveCursor(rows.length - 1);
    } else if (event.key === "PageDown") {
      event.preventDefault();
      moveCursor(cursor + pageSize);
    } else if (event.key === "PageUp") {
      event.preventDefault();
      moveCursor(cursor - pageSize);
    } else if (event.key === "F2" && active) {
      event.preventDefault();
      startEdit(active);
    } else if (event.key === "Enter" && active) {
      event.preventDefault();
      setSelected(active.id);
    } else if (event.key === "Escape") {
      setSelected(null);
      setSelection([]);
      setSelectionAnchor(null);
    }
  };

  const changeValues = (values: EditValues, isDraft: boolean) => {
    if (isDraft) setDraft(values);
    else setEditing(values);
  };

  const toggleSplit = (values: EditValues, isDraft: boolean) => {
    if (values.splits.length > 0) {
      changeValues({ ...values, splits: [] }, isDraft);
      return;
    }
    const total = parseAmount(values.amount);
    const amount = typeof total === "number" && total !== 0 ? total : 0;
    const firstHalf = Math.trunc(amount / 2);
    const other =
      categoryOptions.find((name) => normalizeName(name) !== normalizeName(values.category)) ??
      values.category;
    changeValues(
      {
        ...values,
        splits: [
          { category: values.category, amount: amountInput(firstHalf) },
          { category: other, amount: amountInput(amount - firstHalf) },
        ],
      },
      isDraft,
    );
  };

  const updateSplit = (
    values: EditValues,
    isDraft: boolean,
    index: number,
    patch: Partial<SplitValues>,
  ) => {
    changeValues(
      {
        ...values,
        splits: values.splits.map((split, item) =>
          item === index ? { ...split, ...patch } : split,
        ),
      },
      isDraft,
    );
  };

  const addSplit = (values: EditValues, isDraft: boolean) => {
    const total = parseAmount(values.amount) ?? 0;
    const used = values.splits.reduce((sum, split) => {
      const value = parseAmount(split.amount);
      return sum + (typeof value === "number" ? value : 0);
    }, 0);
    const category =
      categoryOptions.find(
        (name) => !values.splits.some((split) => normalizeName(split.category) === normalizeName(name)),
      ) ?? values.category;
    changeValues(
      {
        ...values,
        splits: [...values.splits, { category, amount: amountInput(total - used) }],
      },
      isDraft,
    );
  };

  const removeSplit = (values: EditValues, isDraft: boolean, index: number) => {
    if (values.splits.length <= 2) return;
    changeValues(
      { ...values, splits: values.splits.filter((_, item) => item !== index) },
      isDraft,
    );
  };

  const editRow = (values: EditValues, isDraft: boolean, key: string) => {
    const total = parseAmount(values.amount);
    const parts = values.splits.map((split) => parseAmount(split.amount));
    const splitSum = parts.every((part) => typeof part === "number")
      ? parts.reduce<number>((sum, part) => sum + (part as number), 0)
      : null;
    const remaining =
      typeof total === "number" && splitSum !== null ? total - splitSum : null;
    return (
      <Fragment key={key}>
        <tr
          data-draft={isDraft ? "true" : undefined}
          className="bg-brand-soft/40"
          onKeyDown={(event) => {
            const target = event.target as HTMLElement;
            if (event.key === "Escape") {
              event.preventDefault();
              if (isDraft) setDraft(null);
              else setEditing(null);
            } else if (event.key === "Enter" && target.tagName !== "BUTTON") {
              event.preventDefault();
              if (isDraft) void saveDraft();
              else void saveEdit(event.ctrlKey || event.metaKey, true);
            }
          }}
        >
      <td>
        <input
          ref={editInputRef}
          className="field h-7 w-full text-[12px]"
          type="date"
          value={values.date}
          onChange={(event) =>
            isDraft
              ? setDraft({ ...values, date: event.target.value })
              : setEditing({ ...values, date: event.target.value })
          }
          aria-label={it.ledger.date}
        />
      </td>
      <td>
        <input
          className="field h-7 w-full text-[12px]"
          list="ledger-payees"
          value={values.payee}
          onChange={(event) =>
            isDraft
              ? setDraft({ ...values, payee: event.target.value })
              : setEditing({ ...values, payee: event.target.value })
          }
          aria-label={it.ledger.payee}
        />
      </td>
          <td>
            {values.splits.length > 0 ? (
              <span className="text-[12px] text-brand-strong">
                {it.ledger.split} · {values.splits.length}
              </span>
            ) : (
              <input
                className="field h-7 w-full text-[12px]"
                list="ledger-categories"
                value={values.category}
                onChange={(event) =>
                  isDraft
                    ? setDraft({ ...values, category: event.target.value })
                    : setEditing({ ...values, category: event.target.value })
                }
                aria-label={it.ledger.category}
              />
            )}
          </td>
      <td>
        <input
          className="field h-7 w-full text-[12px]"
          value={values.memo}
          onChange={(event) =>
            isDraft
              ? setDraft({ ...values, memo: event.target.value })
              : setEditing({ ...values, memo: event.target.value })
          }
          aria-label={it.ledger.memo}
        />
      </td>
      <td>
        <select
          className="field h-7 w-full text-[12px]"
          value={values.account}
          onChange={(event) =>
            isDraft
              ? setDraft({ ...values, account: event.target.value })
              : setEditing({ ...values, account: event.target.value })
          }
          aria-label={it.ledger.account}
        >
          {editableAccounts.map((account) => (
            <option key={account.id} value={account.name}>
              {account.name}
            </option>
          ))}
        </select>
      </td>
          <td>
            <div className="flex items-center gap-1">
              <input
                className="field h-7 w-full text-right text-[12px] tnum"
                inputMode="decimal"
                value={values.amount}
                onChange={(event) =>
                  isDraft
                    ? setDraft({ ...values, amount: event.target.value })
                    : setEditing({ ...values, amount: event.target.value })
                }
                aria-label={it.ledger.amount}
                title={it.ledger.inlineHint}
              />
              <button
                type="button"
                className={`btn btn-ghost h-7 shrink-0 px-1.5 text-[10px] ${
                  values.splits.length > 0 ? "bg-brand-soft text-brand-strong" : ""
                }`}
                onClick={() => toggleSplit(values, isDraft)}
                aria-label={
                  values.splits.length > 0 ? it.ledger.splitClose : it.ledger.split
                }
                title={values.splits.length > 0 ? it.ledger.splitClose : it.ledger.split}
                aria-pressed={values.splits.length > 0}
              >
                {values.splits.length > 0 ? it.ledger.splitClose : it.ledger.split}
              </button>
            </div>
          </td>
        </tr>
        {values.splits.length > 0 && (
          <tr
            data-split-editor
            className="bg-brand-soft/20"
            onKeyDown={(event) => {
              const target = event.target as HTMLElement;
              if (event.key === "Escape") {
                event.preventDefault();
                if (isDraft) setDraft(null);
                else setEditing(null);
              } else if (event.key === "Enter" && target.tagName !== "BUTTON") {
                event.preventDefault();
                if (isDraft) void saveDraft();
                else void saveEdit(event.ctrlKey || event.metaKey, true);
              }
            }}
          >
            <td colSpan={6} className="px-3 py-2">
              <div className="flex flex-col gap-2">
                <span className="label">{it.ledger.splitTitle}</span>
                {values.splits.map((split, index) => (
                  <div key={index} className="flex flex-wrap items-end gap-2">
                    <label className="min-w-[180px] flex-1">
                      <span className="label">{it.ledger.splitCategory}</span>
                      <input
                        className="field mt-1 h-7 w-full text-[12px]"
                        list="ledger-categories"
                        value={split.category}
                        onChange={(event) =>
                          updateSplit(values, isDraft, index, { category: event.target.value })
                        }
                        aria-label={`${it.ledger.splitCategory} ${index + 1}`}
                      />
                    </label>
                    <label className="w-[130px]">
                      <span className="label">{it.ledger.splitAmount}</span>
                      <input
                        className="field mt-1 h-7 w-full text-right text-[12px] tnum"
                        inputMode="decimal"
                        value={split.amount}
                        onChange={(event) =>
                          updateSplit(values, isDraft, index, { amount: event.target.value })
                        }
                        aria-label={`${it.ledger.splitAmount} ${index + 1}`}
                      />
                    </label>
                    <button
                      type="button"
                      className="btn btn-ghost h-7 px-2"
                      onClick={() => removeSplit(values, isDraft, index)}
                      disabled={values.splits.length <= 2}
                      aria-label={`${it.ledger.splitRemove} ${index + 1}`}
                      title={it.ledger.splitRemove}
                    >
                      <Icon name="close" size={13} />
                    </button>
                  </div>
                ))}
                <div className="flex flex-wrap items-center gap-3">
                  <button
                    type="button"
                    className="btn btn-ghost h-7 text-[11px]"
                    onClick={() => addSplit(values, isDraft)}
                  >
                    <Icon name="plus" size={12} />
                    {it.ledger.splitAdd}
                  </button>
                  <span
                    className={`text-[11px] ${
                      remaining === 0 ? "text-pos" : "text-muted"
                    }`}
                    role="status"
                  >
                    {it.ledger.splitRemaining}:{" "}
                    <span className="tnum font-560">
                      {remaining === null ? "—" : amountText(remaining)}
                    </span>
                  </span>
                </div>
              </div>
            </td>
          </tr>
        )}
      </Fragment>
    );
  };

  const detail = rows.find((row) => row.id === selected) ?? null;
  const focusCell = (index: number, cell: number) =>
    index === cursor && column === cell
      ? { outline: "1px solid var(--brand-600)", outlineOffset: "-1px" }
      : undefined;

  const totalsText =
    selectionSummary && selectionSummary.totals.length > 0
      ? selectionSummary.totals.map((total) => total.text).join(" · ")
      : "—";

  return (
    <div className="grid grid-cols-12 gap-4">
      <div className="col-span-12">
        <Registro
          embedded
          title={it.ledger.title}
          question={it.ledger.question}
          period={`${formatMonthYear(period.start)} · ${formatNumber(rows.length)} ${it.ledger.count}`}
          filters={
            <>
        <div className="mb-3 flex flex-wrap items-center gap-2">
          <div className="relative min-w-[240px] flex-1">
            <input
              className="field"
              placeholder={it.ledger.search}
              value={query}
              onChange={(event) => onQuery(event.target.value)}
              aria-label={it.ledger.search}
            />
          </div>
          <div className="flex gap-1.5" role="group" aria-label={tr("Filtra per tipo")}>
            {(["all", "expense", "income"] as const).map((value) => (
              <button
                key={value}
                type="button"
                className={`chip ${kind === value ? "chip-active" : ""}`}
                onClick={() => setKind(value)}
                aria-pressed={kind === value}
              >
                {value === "all"
                  ? it.actions.all
                  : value === "expense"
                    ? it.actions.expenses
                    : it.actions.income}
              </button>
            ))}
          </div>
          <button
            type="button"
            className="btn h-8 text-[12px]"
            onClick={() => startNew()}
            disabled={saving || !live || editableAccounts.length === 0}
          >
            <Icon name="plus" size={14} />
            {it.ledger.newEntry}
          </button>
          <button
            type="button"
            className="btn btn-ghost h-8 px-2"
            onClick={() => void runHistory("undo")}
            disabled={saving}
            aria-label={it.actions.undo}
            title={it.actions.undo}
          >
            <Icon name="undo" size={14} />
          </button>
          <button
            type="button"
            className="btn btn-ghost h-8 px-2"
            onClick={() => void runHistory("redo")}
            disabled={saving}
            aria-label={it.actions.redo}
            title={it.actions.redo}
          >
            <Icon name="redo" size={14} />
          </button>
          <button
            type="button"
            className="btn h-8 text-[12px]"
            onClick={() => void copyCsv(period)}
            title={isDesktop() ? it.actions.exportCsv : it.ledger.addUnavailable}
          >
            <Icon name="download" size={14} />
            {it.actions.exportCsv}
          </button>
          <button
            type="button"
            className={`btn h-8 text-[12px] ${reconcileOpen ? "bg-brand-soft text-brand-strong" : ""}`}
            onClick={() => (reconcileOpen ? setReconcileOpen(false) : openReconciliation())}
            aria-pressed={reconcileOpen}
          >
            <Icon name="check" size={14} />
            {it.ledger.reconcile}
          </button>
        </div>

        <div className="mb-3 grid gap-2 sm:grid-cols-2 lg:grid-cols-3 xl:grid-cols-6">
          <label>
            <span className="label">{it.ledger.filterAccount}</span>
            <select
              className="field mt-1 h-8 text-[12px]"
              value={filterAccount}
              onChange={(event) => setFilterAccount(event.target.value)}
              aria-label={it.ledger.filterAccount}
            >
              <option value="">{it.ledger.allAccounts}</option>
              {filterAccounts.map((name) => (
                <option key={name} value={name}>
                  {name}
                </option>
              ))}
            </select>
          </label>
          <label>
            <span className="label">{it.ledger.filterCategory}</span>
            <select
              className="field mt-1 h-8 text-[12px]"
              value={filterCategory}
              onChange={(event) => setFilterCategory(event.target.value)}
              aria-label={it.ledger.filterCategory}
            >
              <option value="">{it.ledger.allCategories}</option>
              {categoryOptions.map((name) => (
                <option key={name} value={name}>
                  {name}
                </option>
              ))}
            </select>
          </label>
          <label>
            <span className="label">{it.ledger.filterPayee}</span>
            <select
              className="field mt-1 h-8 text-[12px]"
              value={filterPayee}
              onChange={(event) => setFilterPayee(event.target.value)}
              aria-label={it.ledger.filterPayee}
            >
              <option value="">{it.ledger.allPayees}</option>
              {payees.map((name) => (
                <option key={name} value={name}>
                  {name}
                </option>
              ))}
            </select>
          </label>
          <label>
            <span className="label">{it.ledger.filterStatus}</span>
            <select
              className="field mt-1 h-8 text-[12px]"
              value={filterStatus}
              onChange={(event) => setFilterStatus(event.target.value)}
              aria-label={it.ledger.filterStatus}
            >
              <option value="">{it.ledger.allStatuses}</option>
              <option value="pending">{it.ledger.statusPending}</option>
              <option value="cleared">{it.ledger.statusCleared}</option>
              <option value="reconciled">{it.ledger.statusReconciled}</option>
            </select>
          </label>
          <label>
            <span className="label">{it.ledger.filterFrom}</span>
            <input
              className="field mt-1 h-8 text-[12px] tnum"
              type="date"
              value={filterFrom}
              max={filterTo || undefined}
              onChange={(event) => setFilterFrom(event.target.value)}
              aria-label={it.ledger.filterFrom}
            />
          </label>
          <label>
            <span className="label">{it.ledger.filterTo}</span>
            <input
              className="field mt-1 h-8 text-[12px] tnum"
              type="date"
              value={filterTo}
              min={filterFrom || undefined}
              onChange={(event) => setFilterTo(event.target.value)}
              aria-label={it.ledger.filterTo}
            />
          </label>
        </div>

        <div className="mb-3 flex flex-wrap items-end gap-2">
          <label className="min-w-[190px]">
            <span className="label">{it.ledger.savedFilter}</span>
            <select
              className="field mt-1 h-8 text-[12px]"
              value={savedFilterId}
              onChange={(event) => applySavedFilter(event.target.value)}
              aria-label={it.ledger.savedFilter}
            >
              <option value="">{it.ledger.noSavedFilter}</option>
              {savedFilters.map((filter) => (
                <option key={filter.id} value={filter.id}>
                  {filter.name}
                </option>
              ))}
            </select>
          </label>
          <button
            type="button"
            className="btn btn-ghost h-8 text-[11px]"
            onClick={newFilter}
          >
            {it.ledger.newFilter}
          </button>
          <label className="min-w-[170px] flex-1">
            <span className="label">{it.ledger.filterName}</span>
            <input
              className="field mt-1 h-8 text-[12px]"
              value={filterName}
              onChange={(event) => setFilterName(event.target.value)}
              aria-label={it.ledger.filterName}
            />
          </label>
          <button
            type="button"
            className="btn h-8 text-[11px]"
            onClick={() => void saveCurrentFilter()}
            disabled={filterBusy}
          >
            {it.ledger.saveFilter}
          </button>
          <button
            type="button"
            className="btn btn-ghost h-8 text-[11px]"
            onClick={() => void removeSavedFilter()}
            disabled={filterBusy || !savedFilterId}
          >
            {it.ledger.deleteFilter}
          </button>
        </div>
        {filterMessage && (
          <p
            className={`mb-3 rounded-[6px] border px-3 py-2 text-[12px] ${
              filterMessage.kind === "error"
                ? "border-neg/30 bg-neg-soft text-neg"
                : "border-pos/30 bg-pos-soft text-pos"
            }`}
            role={filterMessage.kind === "error" ? "alert" : "status"}
          >
            {filterMessage.text}
          </p>
        )}

            </>
          }
          grid={
            <>
        {actionMessage && (
          <p
            className={`mb-3 rounded-[6px] border px-3 py-2 text-[12px] ${
              actionMessage.kind === "error"
                ? "border-neg/30 bg-neg-soft text-neg"
                : "border-pos/30 bg-pos-soft text-pos"
            }`}
            role={actionMessage.kind === "error" ? "alert" : "status"}
          >
            {actionMessage.text}
          </p>
        )}

        <div
          ref={listRef}
          className="h-full overflow-auto rounded-[8px] border border-line"
          role="region"
          aria-label={tr("Movimenti del periodo")}
          tabIndex={0}
          onKeyDown={onGridKeyDown}
          onScroll={onScroll}
          data-ledger-scroll
          data-active-row={active ? cursor : undefined}
        >
          <datalist id="ledger-payees">
            {payees.map((payee) => (
              <option key={payee} value={payee} />
            ))}
          </datalist>
          <datalist id="ledger-categories">
            {categoryOptions.map((name) => (
              <option key={name} value={name} />
            ))}
          </datalist>
          <table className="grid" aria-label={tr("Movimenti del periodo")}>
            <thead>
              <tr>
                <th style={{ width: 96 }}>{it.ledger.date}</th>
                <th>{it.ledger.payee}</th>
                <th>{it.ledger.category}</th>
                <th>{it.ledger.memo}</th>
                <th>{it.ledger.account}</th>
                <th className="text-right">{it.ledger.amount}</th>
              </tr>
            </thead>
            <tbody>
              {rows.length === 0 && !draft && (
                <tr>
                  <td colSpan={6} className="py-10 text-center text-[13px] text-muted">
                    {it.ledger.empty}
                  </td>
                </tr>
              )}
              {start > 0 && (
                <tr aria-hidden="true">
                  <td colSpan={6} style={{ height: start * rowHeight, padding: 0, border: 0 }} />
                </tr>
              )}
              {draft && editRow(draft, true, "draft")}
              {visibleRows.map((row, offset) => {
                const index = start + offset;
                if (editing?.id === row.id) return editRow(editing, false, editing.id);
                return (
                  <tr
                    key={row.posting_id}
                    id={`ledger-row-${index}`}
                    aria-selected={index === cursor}
                    className={`cursor-pointer ${index === cursor ? "bg-brand-soft/70" : ""} ${
                      selectedPostings.has(row.posting_id) ? "ledger-row-selected" : ""
                    }`}
                    data-ledger-row
                    data-posting-id={row.posting_id}
                    data-selected={selectedPostings.has(row.posting_id) ? "true" : undefined}
                    onClick={(event) => {
                      setCursor(index);
                      setSelected(row.id);
                      applySelection(
                        row.posting_id,
                        index,
                        event.shiftKey ? "range" : event.ctrlKey || event.metaKey ? "add" : "set",
                      );
                      listRef.current?.focus();
                    }}
                    onDoubleClick={() => {
                      setCursor(index);
                      startEdit(row);
                    }}
                  >
                    <td className="tnum text-[12px] text-ink-2" style={focusCell(index, 0)}>
                      {formatDate(row.date)}
                    </td>
                    <td className="max-w-[190px] truncate text-[13px]" style={focusCell(index, 1)}>
                      {row.payee || "—"}
                    </td>
                    <td className="text-[12px] text-ink-2" style={focusCell(index, 2)}>
                      {row.category}
                      {(row.splits ?? []).length > 1 && (
                        <span className="ml-1 text-muted">+{(row.splits ?? []).length - 1}</span>
                      )}
                    </td>
                    <td className="max-w-[260px] truncate text-[12px] text-muted" style={focusCell(index, 3)}>
                      {row.memo}
                    </td>
                    <td className="text-[12px] text-ink-2" style={focusCell(index, 4)}>
                      {row.account}
                    </td>
                    <td className="text-right" style={focusCell(index, 5)}>
                      <Money
                        value={row.amount}
                        privacy={privacy}
                        tone="signed"
                        className="text-[13px]"
                      />
                    </td>
                  </tr>
                );
              })}
              {end < rows.length && (
                <tr aria-hidden="true">
                  <td
                    colSpan={6}
                    style={{ height: (rows.length - end) * rowHeight, padding: 0, border: 0 }}
                  />
                </tr>
              )}
            </tbody>
          </table>
        </div>
            </>
          }
          status={
            <div className="flex flex-wrap items-baseline justify-between gap-x-6 gap-y-2">
              <p
                className="text-[12px] text-ink-2"
                role="status"
                data-selection-count={selectionSummary?.count ?? 0}
              >
                {selection.length === 0
                  ? tr("Nessun movimento selezionato")
                  : tr("{n} movimenti selezionati", {
                      n: selectionSummary?.count ?? selection.length,
                    })}
                {selectionSummary && selectionSummary.missing > 0
                  ? ` · ${tr("{n} non trovati", { n: selectionSummary.missing })}`
                  : ""}
              </p>
              <p className="flex items-baseline gap-2">
                <span className="text-[12px] text-muted">{tr("Somma della selezione")}</span>
                <span
                  className="tnum font-serif text-[18px]"
                  data-selection-total={
                    privacy || selection.length === 0 ? undefined : totalsText
                  }
                >
                  {selection.length === 0 ? "—" : totalsText}
                </span>
              </p>
              <p className="flex items-center gap-1.5 text-[11px] text-muted">
                <Icon name={saving ? "alert" : "ledger"} size={13} />
                {saving ? it.ledger.saving : it.ledger.hint}
              </p>
              {selectionError && (
                <p className="text-[11px] text-neg" role="alert">
                  {selectionError}
                </p>
              )}
            </div>
          }
        />
      </div>

      {reconcileOpen && (
        <Card
          className="col-span-12"
          title={it.ledger.reconcileTitle}
          hint={it.ledger.reconcileHint}
          action={
            <button
              type="button"
              className="btn btn-ghost h-7 px-2"
              onClick={() => setReconcileOpen(false)}
              aria-label={it.actions.close}
            >
              <Icon name="close" size={14} />
            </button>
          }
        >
          <div className="flex flex-wrap items-end gap-3">
            <label className="min-w-[220px] flex-1">
              <span className="label">{it.ledger.reconcileAccount}</span>
              <select
                className="field mt-1 h-8"
                value={reconcileAccount}
                onChange={(event) => changeReconcileAccount(event.target.value)}
                disabled={reconcileBusy}
              >
                {reconcileAccounts.map((account) => (
                  <option key={account.id} value={account.id}>
                    {account.name}
                  </option>
                ))}
              </select>
            </label>
            <label className="min-w-[190px]">
              <span className="label">{it.ledger.reconcileStatement}</span>
              <input
                className="field mt-1 h-8 tnum"
                value={statement}
                onChange={(event) => setStatement(event.target.value)}
                inputMode="decimal"
                aria-label={it.ledger.reconcileStatement}
              />
            </label>
            <button
              type="button"
              className="btn h-8 text-[12px]"
              onClick={refreshReconciliation}
              disabled={reconcileBusy}
            >
              {it.ledger.reconcileUpdate}
            </button>
          </div>
          <p className="mt-2 text-[11px] text-muted">{it.ledger.reconcileBookHint}</p>

          {reconcileError && (
            <p
              className="mt-3 rounded-[6px] border border-neg/30 bg-neg-soft px-3 py-2 text-[12px] text-neg"
              role="alert"
            >
              {it.ledger.reconcileError}: {reconcileError}
            </p>
          )}

          {reconcileBusy && !reconciliation && (
            <p className="mt-3 text-[12px] text-muted">{it.ledger.reconcileLoading}</p>
          )}

          {reconciliation && (
            <>
              <dl className="mt-4 grid gap-2 sm:grid-cols-2 xl:grid-cols-6">
                {[
                  { label: it.ledger.reconcileOpening, value: reconciliation.opening },
                  { label: it.ledger.reconcileMovements, value: reconciliation.movements },
                  { label: it.ledger.reconcileBook, value: reconciliation.book_balance },
                  { label: it.ledger.reconcileReconciled, value: reconciliation.reconciled },
                  { label: it.ledger.reconcileStatementShort, value: reconciliation.statement },
                ].map((stat) => (
                  <div
                    key={stat.label}
                    className="rounded-[7px] border border-line bg-base/50 px-3 py-2"
                  >
                    <dt className="label">{stat.label}</dt>
                    <dd className="mt-1">
                      <Money
                        value={stat.value}
                        privacy={privacy}
                        tone="signed"
                        className="text-[13px]"
                      />
                    </dd>
                  </div>
                ))}
                <div
                  className={`rounded-[7px] border px-3 py-2 ${
                    reconciliation.difference.minor === 0
                      ? "border-pos/30 bg-pos-soft"
                      : "border-neg/30 bg-neg-soft"
                  }`}
                >
                  <dt className="label">{it.ledger.reconcileDifference}</dt>
                  <dd className="mt-1">
                    <Money
                      value={reconciliation.difference}
                      privacy={privacy}
                      tone="signed"
                      className="text-[13px] font-560"
                    />
                  </dd>
                </div>
              </dl>

              <div className="mt-3 flex flex-wrap items-center justify-between gap-2">
                <div className="text-[12px] text-ink-2">
                  {it.ledger.reconcileRows} · {formatNumber(reconciliation.reconciled_count)}/
                  {formatNumber(reconciliation.rows.length)} {it.ledger.reconcileCount}
                </div>
                <div className="flex gap-1.5">
                  <button
                    type="button"
                    className="btn h-7 text-[11px]"
                    onClick={() => void setRowsReconciled(reconciliation.rows, true)}
                    disabled={reconcileBusy || reconciliation.rows.length === 0}
                  >
                    {it.ledger.reconcileAll}
                  </button>
                  <button
                    type="button"
                    className="btn h-7 text-[11px]"
                    onClick={() => void setRowsReconciled(reconciliation.rows, false)}
                    disabled={reconcileBusy || reconciliation.reconciled_count === 0}
                  >
                    {it.ledger.reconcileNone}
                  </button>
                </div>
              </div>

              <div className="mt-2 max-h-[38vh] overflow-auto rounded-[8px] border border-line">
                <table className="grid" aria-label={it.ledger.reconcileRows}>
                  <thead>
                    <tr>
                      <th style={{ width: 46 }} aria-label={it.ledger.reconcile} />
                      <th style={{ width: 92 }}>{it.ledger.date}</th>
                      <th>{it.ledger.memo}</th>
                      <th>{it.ledger.payee}</th>
                      <th>{it.ledger.category}</th>
                      <th className="text-right">{it.ledger.amount}</th>
                    </tr>
                  </thead>
                  <tbody>
                    {reconciliation.rows.length === 0 && (
                      <tr>
                        <td colSpan={6} className="py-8 text-center text-[12px] text-muted">
                          {it.ledger.reconcileNoRows}
                        </td>
                      </tr>
                    )}
                    {reconciliation.rows.map((row) => {
                      const checked = row.status === "reconciled";
                      return (
                        <tr key={row.posting_id} className={checked ? "bg-pos-soft/40" : ""}>
                          <td>
                            <input
                              type="checkbox"
                              checked={checked}
                              onChange={() => void setRowsReconciled([row], !checked)}
                              disabled={reconcileBusy}
                              aria-label={`${it.ledger.reconcileRowLabel} ${formatDate(row.date)}`}
                            />
                          </td>
                          <td className="tnum text-[12px] text-ink-2">{formatDate(row.date)}</td>
                          <td className="max-w-[300px] truncate text-[12px]">{row.memo}</td>
                          <td className="max-w-[150px] truncate text-[12px] text-ink-2">
                            {row.payee || "—"}
                          </td>
                          <td className="text-[12px] text-ink-2">{row.category}</td>
                          <td className="text-right">
                            <Money
                              value={row.amount}
                              privacy={privacy}
                              tone="signed"
                              className="text-[12px]"
                            />
                          </td>
                        </tr>
                      );
                    })}
                  </tbody>
                </table>
              </div>
            </>
          )}
        </Card>
      )}

      {detail && (
        <Card
          className="col-span-12 xl:col-span-6"
          title={it.ledger.detail}
          action={
            <button
              type="button"
              className="btn btn-ghost h-7 px-2"
              onClick={() => setSelected(null)}
              aria-label={it.actions.close}
            >
              <Icon name="close" size={14} />
            </button>
          }
        >
          <dl className="grid grid-cols-2 gap-x-6 gap-y-3 text-[13px]">
            <div>
              <dt className="label">{it.ledger.date}</dt>
              <dd className="tnum mt-1">{formatDate(detail.date)}</dd>
            </div>
            <div>
              <dt className="label">{it.ledger.amount}</dt>
              <dd className="mt-1">
                <Money value={detail.amount} privacy={privacy} tone="signed" />
              </dd>
            </div>
            <div>
              <dt className="label">{it.ledger.payee}</dt>
              <dd className="mt-1">{detail.payee || "—"}</dd>
            </div>
            <div>
              <dt className="label">{it.ledger.category}</dt>
              <dd className="mt-1">{detail.category}</dd>
            </div>
            <div>
              <dt className="label">{it.ledger.account}</dt>
              <dd className="mt-1">{detail.account}</dd>
            </div>
            <div>
              <dt className="label">{it.ledger.status}</dt>
              <dd className="mt-1">
                {(statusOverrides[detail.id] ?? detail.status) === "reconciled"
                  ? it.ledger.statusReconciled
                  : (statusOverrides[detail.id] ?? detail.status) === "pending"
                    ? it.ledger.statusPending
                    : it.ledger.statusCleared}
              </dd>
            </div>
            <div className="col-span-2">
              <dt className="label">{it.ledger.memo}</dt>
              <dd className="mt-1 text-ink-2">{detail.memo || "—"}</dd>
            </div>
            {(detail.splits ?? []).length > 1 && (
              <div className="col-span-2">
                <dt className="label">{it.ledger.splitTitle}</dt>
                <dd className="mt-1 divide-y divide-line rounded-[6px] border border-line">
                  {(detail.splits ?? []).map((split, index) => (
                    <div
                      key={`${split.category_id}-${index}`}
                      className="flex items-center justify-between gap-3 px-3 py-1.5 text-[12px]"
                    >
                      <span className="text-ink-2">{split.category}</span>
                      <Money value={split.amount} privacy={privacy} tone="signed" />
                    </div>
                  ))}
                </dd>
              </div>
            )}
          </dl>
        </Card>
      )}
    </div>
  );
}

async function copyCsv(period: {
  label: string;
  ledger: {
    date: string;
    account: string;
    category: string;
    payee: string;
    memo: string;
    amount: { text: string };
  }[];
}) {
  if (!isDesktop()) return;
  const { desktop } = await import("../lib/tauri");
  await desktop.exportCsv(period.label);
}
