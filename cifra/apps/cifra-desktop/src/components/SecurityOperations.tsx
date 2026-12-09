import { useEffect, useState } from "react";
import type { FormEvent } from "react";
import type { DemoBundle, SecurityOperationInput } from "../bindings.specta";
import { createCurrencyAccount, executeSecurityOperation } from "../lib/backend";
import { parseLocalizedNumber } from "../lib/format";
import { it } from "../lib/i18n";
import { Card } from "./Card";
import { Icon } from "./Icons";

type OperationKind = SecurityOperationInput["kind"];

const OPERATIONS: OperationKind[] = [
  "buy",
  "sell",
  "swap",
  "dividend",
  "coupon",
  "split",
  "fee",
  "transfer",
];

function todayIso(): string {
  const now = new Date();
  const month = String(now.getMonth() + 1).padStart(2, "0");
  const day = String(now.getDate()).padStart(2, "0");
  return `${now.getFullYear()}-${month}-${day}`;
}

function decimalFrom(text: string): string | null {
  const parsed = parseLocalizedNumber(text.trim());
  return parsed === null ? null : String(parsed);
}

function minorFrom(text: string): number | null {
  const parsed = parseLocalizedNumber(text.trim());
  return parsed === null ? null : Math.round(parsed * 100);
}

/** Form unico per le operazioni titoli; i calcoli restano nel motore Rust. */
export function SecurityOperations({
  bundle,
  onBundle,
}: {
  bundle: DemoBundle;
  onBundle: (bundle: DemoBundle) => void;
}) {
  const securities = bundle.portfolio.securities;
  const holdingAccounts = bundle.accounts.filter(
    (account) => account.kind === "security",
  );
  const cashAccounts = bundle.accounts.filter((account) => account.kind === "asset");
  const incomeCategories = bundle.categories.filter((category) => category.kind === "income");
  const expenseCategories = bundle.categories.filter((category) => category.kind === "expense");

  const [kind, setKind] = useState<OperationKind>("buy");
  const [date, setDate] = useState(todayIso());
  const [securityId, setSecurityId] = useState("");
  const [destinationSecurityId, setDestinationSecurityId] = useState("");
  const [accountId, setAccountId] = useState("");
  const [cashId, setCashId] = useState("");
  const [destinationId, setDestinationId] = useState("");
  const [quantity, setQuantity] = useState("1");
  const [transferQuantity, setTransferQuantity] = useState("");
  const [destinationQuantity, setDestinationQuantity] = useState("1");
  const [price, setPrice] = useState("");
  const [fees, setFees] = useState("");
  const [amount, setAmount] = useState("");
  const [categoryId, setCategoryId] = useState("");
  const [method, setMethod] = useState("fifo");
  const [ratio, setRatio] = useState("2");
  const [memo, setMemo] = useState("");
  const [newAccountName, setNewAccountName] = useState("");
  const [error, setError] = useState<string | null>(null);
  const [notice, setNotice] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);

  useEffect(() => {
    setCategoryId("");
  }, [kind]);

  const labels: Record<OperationKind, string> = {
    buy: it.portfolio.operationBuy,
    sell: it.portfolio.operationSell,
    swap: it.portfolio.operationSwap,
    dividend: it.portfolio.operationDividend,
    coupon: it.portfolio.operationCoupon,
    split: it.portfolio.operationSplit,
    fee: it.portfolio.operationFee,
    transfer: it.portfolio.operationTransfer,
  };
  const needsSecurity = kind !== "fee";
  const needsCash =
    kind === "buy" ||
    kind === "sell" ||
    kind === "swap" ||
    kind === "dividend" ||
    kind === "coupon";
  const needsQuantity = kind === "buy" || kind === "sell" || kind === "swap";
  const needsPrice = kind === "buy" || kind === "sell" || kind === "swap";
  const needsFees = kind === "buy" || kind === "sell" || kind === "swap";
  const needsAmount = kind === "dividend" || kind === "coupon" || kind === "fee";
  const needsCategory = kind !== "split" && kind !== "transfer";
  const securityAccount = accountId || holdingAccounts[0]?.id || "";
  const cashAccount = cashId || cashAccounts[0]?.id || "";
  const selectedSecurity = securityId || securities[0]?.id || "";
  const swapDestinationSecurity =
    destinationSecurityId ||
    securities.find((security) => security.id !== selectedSecurity)?.id ||
    "";
  const destination =
    destinationId ||
    holdingAccounts.find((account) => account.id !== securityAccount)?.id ||
    "";
  const defaultCategory = (
    kind === "dividend" || kind === "coupon" ? incomeCategories[0] : expenseCategories[0]
  )?.id;
  const categories = kind === "dividend" || kind === "coupon" ? incomeCategories : expenseCategories;

  const fail = (cause: unknown) => {
    setNotice(null);
    setError(cause instanceof Error ? cause.message : it.portfolio.operationFailed);
  };

  async function submit(event: FormEvent) {
    event.preventDefault();
    setError(null);
    setNotice(null);
    if (needsSecurity && !selectedSecurity) {
      setError(it.portfolio.operationNoSecurities);
      return;
    }
    if (kind !== "fee" && !securityAccount) {
      setError(it.portfolio.operationNoAccount);
      return;
    }
    if (needsCash && !cashAccount) {
      setError(it.portfolio.operationNoCash);
      return;
    }
    if (kind === "transfer" && !destination) {
      setError(it.portfolio.operationNoAccount);
      return;
    }
    if (kind === "swap" && !swapDestinationSecurity) {
      setError(it.portfolio.operationNoSecurities);
      return;
    }
    const quantityValue = needsQuantity ? decimalFrom(quantity) : null;
    if (needsQuantity && quantityValue === null) {
      setError(it.portfolio.operationQuantity);
      return;
    }
    // Campo vuoto = trasferisci l'intera posizione; una quantità esplicita
    // abilita il trasferimento parziale. La validazione positiva resta nel
    // motore Rust.
    const transferQuantityValue =
      kind === "transfer" && transferQuantity.trim()
        ? decimalFrom(transferQuantity)
        : null;
    if (kind === "transfer" && transferQuantity.trim() && transferQuantityValue === null) {
      setError(it.portfolio.operationTransferQuantity);
      return;
    }
    const priceValue = needsPrice ? decimalFrom(price) : null;
    if (needsPrice && priceValue === null) {
      setError(it.portfolio.operationPrice);
      return;
    }
    const feeValue = needsFees && fees.trim() ? minorFrom(fees) : 0;
    if (feeValue === null) {
      setError(it.portfolio.operationFees);
      return;
    }
    const amountValue = needsAmount ? minorFrom(amount) : 0;
    if (needsAmount && (amountValue === null || amountValue <= 0)) {
      setError(it.portfolio.operationAmount);
      return;
    }
    if (kind === "split" && decimalFrom(ratio) === null) {
      setError(it.portfolio.operationRatio);
      return;
    }
    const destinationQuantityValue =
      kind === "swap" ? decimalFrom(destinationQuantity) : null;
    if (kind === "swap" && destinationQuantityValue === null) {
      setError(it.portfolio.operationQuantity);
      return;
    }

    const request: SecurityOperationInput = {
      kind,
      date,
      security_id: needsSecurity ? selectedSecurity : null,
      destination_security_id:
        kind === "swap" ? swapDestinationSecurity : null,
      destination_quantity: destinationQuantityValue,
      account_id: kind === "fee" ? cashAccount : securityAccount,
      cash_account_id: needsCash ? cashAccount : null,
      destination_account_id: kind === "transfer" ? destination : null,
      quantity: kind === "transfer" ? transferQuantityValue : quantityValue,
      unit_price: priceValue,
      fees_minor: feeValue,
      amount_minor: amountValue,
      category_id: needsCategory ? categoryId || defaultCategory || null : null,
      method: kind === "sell" || kind === "swap" ? method : null,
      ratio: kind === "split" ? ratio : null,
      memo,
    };

    setBusy(true);
    try {
      onBundle(await executeSecurityOperation(request));
      setNotice(it.portfolio.operationSaved);
      setFees("");
      setAmount("");
      setTransferQuantity("");
      setMemo("");
    } catch (cause) {
      fail(cause);
    } finally {
      setBusy(false);
    }
  }

  async function openHoldingAccount(event: FormEvent) {
    event.preventDefault();
    setError(null);
    setNotice(null);
    const name = newAccountName.trim();
    if (!name) return;
    setBusy(true);
    try {
      const updated = await createCurrencyAccount({
        name,
        kind: "security_holding",
        currency: holdingAccounts[0]?.currency ?? "EUR",
        opened_on: date,
      });
      onBundle(updated);
      setNewAccountName("");
      setNotice(it.portfolio.operationSaved);
    } catch (cause) {
      fail(cause);
    } finally {
      setBusy(false);
    }
  }

  return (
    <Card
      className="col-span-12"
      title={it.portfolio.operations}
      hint={it.portfolio.operationsHint}
    >
      <form className="grid grid-cols-1 gap-3 sm:grid-cols-2 xl:grid-cols-4" onSubmit={submit}>
        <label className="block text-[11px] text-muted">
          {it.portfolio.operationType}
          <select
            className="field mt-1 h-8 w-full"
            value={kind}
            onChange={(event) => setKind(event.target.value as OperationKind)}
          >
            {OPERATIONS.map((operation) => (
              <option key={operation} value={operation}>
                {labels[operation]}
              </option>
            ))}
          </select>
        </label>
        <label className="block text-[11px] text-muted">
          {it.portfolio.operationDate}
          <input
            type="date"
            className="field mt-1 h-8 w-full"
            value={date}
            onChange={(event) => setDate(event.target.value)}
            required
          />
        </label>
        {needsSecurity && (
          <label className="block text-[11px] text-muted">
            {it.portfolio.operationSecurity}
            <select
              className="field mt-1 h-8 w-full"
              value={selectedSecurity}
              onChange={(event) => setSecurityId(event.target.value)}
            >
              {securities.length === 0 && (
                <option value="">{it.portfolio.operationNoSecurities}</option>
              )}
              {securities.map((security) => (
                <option key={security.id} value={security.id}>
                  {security.name} · {security.kind_label}
                </option>
              ))}
            </select>
          </label>
        )}
        {kind === "swap" && (
          <label className="block text-[11px] text-muted">
            {it.portfolio.operationDestinationSecurity}
            <select
              className="field mt-1 h-8 w-full"
              value={swapDestinationSecurity}
              onChange={(event) => setDestinationSecurityId(event.target.value)}
            >
              {securities.length < 2 && (
                <option value="">{it.portfolio.operationNoSecurities}</option>
              )}
              {securities
                .filter((security) => security.id !== selectedSecurity)
                .map((security) => (
                  <option key={security.id} value={security.id}>
                    {security.name} · {security.kind_label}
                  </option>
                ))}
            </select>
          </label>
        )}
        {kind !== "fee" && (
          <label className="block text-[11px] text-muted">
            {it.portfolio.operationSecurityAccount}
            <select
              className="field mt-1 h-8 w-full"
              value={securityAccount}
              onChange={(event) => setAccountId(event.target.value)}
            >
              {holdingAccounts.length === 0 && (
                <option value="">{it.portfolio.operationNoAccount}</option>
              )}
              {holdingAccounts.map((account) => (
                <option key={account.id} value={account.id}>
                  {account.name}
                </option>
              ))}
            </select>
          </label>
        )}
        {needsCash && (
          <label className="block text-[11px] text-muted">
            {it.portfolio.operationCashAccount}
            <select
              className="field mt-1 h-8 w-full"
              value={cashAccount}
              onChange={(event) => setCashId(event.target.value)}
            >
              {cashAccounts.length === 0 && (
                <option value="">{it.portfolio.operationNoCash}</option>
              )}
              {cashAccounts.map((account) => (
                <option key={account.id} value={account.id}>
                  {account.name}
                </option>
              ))}
            </select>
          </label>
        )}
        {kind === "transfer" && (
          <label className="block text-[11px] text-muted">
            {it.portfolio.operationDestination}
            <select
              className="field mt-1 h-8 w-full"
              value={destination}
              onChange={(event) => setDestinationId(event.target.value)}
            >
              {holdingAccounts.length < 2 && (
                <option value="">{it.portfolio.operationNoAccount}</option>
              )}
              {holdingAccounts.map((account) => (
                <option key={account.id} value={account.id}>
                  {account.name}
                </option>
              ))}
            </select>
          </label>
        )}
        {(needsQuantity || kind === "transfer") && (
          <label className="block text-[11px] text-muted">
            {kind === "transfer"
              ? it.portfolio.operationTransferQuantity
              : it.portfolio.operationQuantity}
            <input
              className="field mt-1 h-8 w-full tnum"
              inputMode="decimal"
              value={kind === "transfer" ? transferQuantity : quantity}
              onChange={(event) =>
                kind === "transfer"
                  ? setTransferQuantity(event.target.value)
                  : setQuantity(event.target.value)
              }
              required={needsQuantity}
            />
          </label>
        )}
        {kind === "swap" && (
          <label className="block text-[11px] text-muted">
            {it.portfolio.operationDestinationQuantity}
            <input
              className="field mt-1 h-8 w-full tnum"
              inputMode="decimal"
              value={destinationQuantity}
              onChange={(event) => setDestinationQuantity(event.target.value)}
              required
            />
          </label>
        )}
        {needsPrice && (
          <label className="block text-[11px] text-muted">
            {it.portfolio.operationPrice}
            <input
              className="field mt-1 h-8 w-full tnum"
              inputMode="decimal"
              value={price}
              onChange={(event) => setPrice(event.target.value)}
              required
            />
          </label>
        )}
        {needsFees && (
          <label className="block text-[11px] text-muted">
            {it.portfolio.operationFees}
            <input
              className="field mt-1 h-8 w-full tnum"
              inputMode="decimal"
              value={fees}
              onChange={(event) => setFees(event.target.value)}
            />
          </label>
        )}
        {needsAmount && (
          <label className="block text-[11px] text-muted">
            {it.portfolio.operationAmount}
            <input
              className="field mt-1 h-8 w-full tnum"
              inputMode="decimal"
              value={amount}
              onChange={(event) => setAmount(event.target.value)}
              required
            />
          </label>
        )}
        {(kind === "sell" || kind === "swap") && (
          <label className="block text-[11px] text-muted">
            {it.portfolio.operationMethod}
            <select
              className="field mt-1 h-8 w-full"
              value={method}
              onChange={(event) => setMethod(event.target.value)}
            >
              <option value="fifo">{it.portfolio.operationMethodFifo}</option>
              <option value="lifo">{it.portfolio.operationMethodLifo}</option>
              <option value="average">{it.portfolio.operationMethodAverage}</option>
            </select>
          </label>
        )}
        {kind === "split" && (
          <label className="block text-[11px] text-muted">
            {it.portfolio.operationRatio}
            <input
              className="field mt-1 h-8 w-full tnum"
              inputMode="decimal"
              value={ratio}
              onChange={(event) => setRatio(event.target.value)}
              required
            />
          </label>
        )}
        {needsCategory && (
          <label className="block text-[11px] text-muted">
            {it.portfolio.operationCategory}
            <select
              className="field mt-1 h-8 w-full"
              value={categoryId || defaultCategory || ""}
              onChange={(event) => setCategoryId(event.target.value)}
            >
              {categories.map((category) => (
                <option key={category.id} value={category.id}>
                  {category.name}
                </option>
              ))}
              {categories.length === 0 && (
                <option value="">{it.portfolio.operationSelect}</option>
              )}
            </select>
          </label>
        )}
        <label className="block text-[11px] text-muted sm:col-span-2">
          {it.portfolio.operationMemo}
          <input
            className="field mt-1 h-8 w-full"
            value={memo}
            onChange={(event) => setMemo(event.target.value)}
          />
        </label>
        <div className="flex items-end sm:col-span-2 xl:col-span-4">
          <button type="submit" className="btn btn-ghost h-8 px-3 text-[12px] text-brand" disabled={busy}>
            {it.portfolio.operationSubmit}
          </button>
        </div>
      </form>

      {kind === "transfer" && holdingAccounts.length < 2 && (
        <form className="mt-5 border-t border-line pt-4" onSubmit={openHoldingAccount}>
          <p className="mb-2 flex items-center gap-1.5 text-[11px] text-muted">
            <Icon name="alert" size={13} />
            {it.portfolio.operationNewAccountHint}
          </p>
          <div className="flex flex-wrap items-end gap-3">
            <label className="block text-[11px] text-muted">
              {it.portfolio.operationNewAccountName}
              <input
                className="field mt-1 h-8 w-56"
                value={newAccountName}
                onChange={(event) => setNewAccountName(event.target.value)}
                required
              />
            </label>
            <button
              type="submit"
              className="btn btn-ghost h-8 px-3 text-[12px] text-brand"
              disabled={busy}
            >
              {it.portfolio.operationNewAccountCreate}
            </button>
          </div>
        </form>
      )}

      <div className="mt-4 space-y-1 text-[11px] leading-relaxed text-muted">
        <p>{it.portfolio.operationFeeHint}</p>
        {kind === "split" && <p>{it.portfolio.operationSplitHint}</p>}
        {kind === "transfer" && <p>{it.portfolio.operationTransferHint}</p>}
        {kind === "swap" && <p>{it.portfolio.operationSwapHint}</p>}
      </div>
      {notice && (
        <p role="status" className="mt-2 text-[12px] text-pos">
          {notice}
        </p>
      )}
      {error && (
        <p role="alert" className="mt-2 text-[12px] text-neg">
          {error}
        </p>
      )}
    </Card>
  );
}
