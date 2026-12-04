import { useState } from "react";
import type { FormEvent } from "react";
import type { ScreenProps } from "../App";
import { Card, Stat } from "../components/Card";
import { Icon } from "../components/Icons";
import { InvoiceTable } from "../components/InvoiceTable";
import { Money } from "../components/Money";
import { createInvoice, payInvoice } from "../lib/backend";
import { parseLocalizedNumber } from "../lib/format";
import { it, tr } from "../lib/i18n";

function todayIso(): string {
  const now = new Date();
  const month = String(now.getMonth() + 1).padStart(2, "0");
  const day = String(now.getDate()).padStart(2, "0");
  return `${now.getFullYear()}-${month}-${day}`;
}

export function Billing({ bundle, privacy, onBundle }: ScreenProps) {
  const billing = bundle.billing;
  const today = todayIso();
  const incomeCategories = bundle.categories.filter((category) => category.kind === "income");
  const assetAccounts = bundle.accounts.filter((account) => account.kind === "asset");

  const [customer, setCustomer] = useState("");
  const [number, setNumber] = useState("");
  const [description, setDescription] = useState("");
  const [issuedOn, setIssuedOn] = useState(today);
  const [dueOn, setDueOn] = useState(today);
  const [amount, setAmount] = useState("");
  const [categoryId, setCategoryId] = useState(incomeCategories[0]?.id ?? "");
  const [accountId, setAccountId] = useState(assetAccounts[0]?.id ?? "");
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);

  const fail = (cause: unknown) => {
    setError(cause instanceof Error ? cause.message : tr("Operazione non riuscita."));
  };

  async function submit(event: FormEvent) {
    event.preventDefault();
    const parsed = parseLocalizedNumber(amount);
    const minor = parsed === null ? 0 : Math.round(parsed * 100);
    if (minor <= 0) {
      setError(tr("Inserisci un importo valido."));
      return;
    }
    if (!categoryId) {
      setError(tr("Seleziona una categoria di entrata."));
      return;
    }
    setBusy(true);
    setError(null);
    try {
      const updated = await createInvoice({
        customer,
        number,
        description,
        issued_on: issuedOn,
        due_on: dueOn,
        amount_minor: minor,
        category_id: categoryId,
      });
      onBundle(updated);
      setCustomer("");
      setNumber("");
      setDescription("");
      setAmount("");
      setDueOn(issuedOn);
    } catch (cause) {
      fail(cause);
    } finally {
      setBusy(false);
    }
  }

  async function pay(id: string) {
    if (!accountId) return;
    setBusy(true);
    setError(null);
    try {
      onBundle(await payInvoice({ id, account_id: accountId, date: today }));
    } catch (cause) {
      fail(cause);
    } finally {
      setBusy(false);
    }
  }

  return (
    <div className="grid grid-cols-12 gap-4">
      <div
        role="note"
        className="col-span-12 flex items-start gap-2 rounded-[10px] border border-line bg-brand-soft/40 px-4 py-3 text-[12px] leading-relaxed text-ink-2"
      >
        <Icon name="alert" size={14} />
        <span>{it.billing.disclaimer}</span>
      </div>

      <Card className="col-span-12" title={it.billing.title} hint={it.billing.invoices}>
        <div className="grid grid-cols-1 gap-6 sm:grid-cols-3">
          <Stat
            label={it.billing.outstanding}
            value={<Money value={billing.outstanding} privacy={privacy} />}
            note={tr("{n} aperte", { n: billing.open_count })}
          />
          <Stat
            label={it.billing.overdue}
            value={<Money value={billing.overdue} privacy={privacy} />}
            note={tr("{n} scadute", { n: billing.overdue_count })}
            tone={billing.overdue_count > 0 ? "neg" : undefined}
          />
          <Stat
            label={it.billing.paid}
            value={<Money value={billing.paid} privacy={privacy} />}
            note={tr("{n} incassate", { n: billing.paid_count })}
            tone="pos"
          />
        </div>
      </Card>

      <Card className="col-span-12 xl:col-span-4" title={it.billing.newInvoice}>
        <form className="space-y-3" onSubmit={submit}>
          <label className="block text-[11px] text-muted">
            {it.billing.customer}
            <input
              className="field mt-1 h-8 w-full"
              value={customer}
              onChange={(event) => setCustomer(event.target.value)}
              required
            />
          </label>
          <label className="block text-[11px] text-muted">
            {it.billing.number}
            <input
              className="field mt-1 h-8 w-full"
              value={number}
              onChange={(event) => setNumber(event.target.value)}
            />
            <span className="mt-0.5 block text-[10px] text-muted">{it.billing.numberHint}</span>
          </label>
          <label className="block text-[11px] text-muted">
            {it.billing.description}
            <input
              className="field mt-1 h-8 w-full"
              value={description}
              onChange={(event) => setDescription(event.target.value)}
              required
            />
          </label>
          <div className="grid grid-cols-2 gap-3">
            <label className="block text-[11px] text-muted">
              {it.billing.issuedOn}
              <input
                type="date"
                className="field mt-1 h-8 w-full"
                value={issuedOn}
                onChange={(event) => setIssuedOn(event.target.value)}
                required
              />
            </label>
            <label className="block text-[11px] text-muted">
              {it.billing.dueOn}
              <input
                type="date"
                className="field mt-1 h-8 w-full"
                value={dueOn}
                onChange={(event) => setDueOn(event.target.value)}
                required
              />
            </label>
          </div>
          <label className="block text-[11px] text-muted">
            {it.billing.amount}
            <input
              className="field mt-1 h-8 w-full tnum"
              inputMode="decimal"
              value={amount}
              onChange={(event) => setAmount(event.target.value)}
              required
            />
          </label>
          <label className="block text-[11px] text-muted">
            {it.billing.category}
            <select
              className="field mt-1 h-8 w-full"
              value={categoryId}
              onChange={(event) => setCategoryId(event.target.value)}
            >
              {incomeCategories.map((category) => (
                <option key={category.id} value={category.id}>
                  {category.name}
                </option>
              ))}
            </select>
          </label>
          <button
            type="submit"
            className="btn btn-ghost h-8 w-full px-3 text-[12px] text-brand"
            disabled={busy}
          >
            {it.billing.create}
          </button>
          {error && (
            <p role="alert" className="text-[12px] text-neg">
              {error}
            </p>
          )}
        </form>
      </Card>

      <Card
        className="col-span-12 min-w-0 xl:col-span-8"
        title={it.billing.invoices}
        action={
          <label className="flex items-center gap-2 text-[11px] text-muted">
            {it.billing.collectAccount}
            <select
              className="field h-7"
              value={accountId}
              onChange={(event) => setAccountId(event.target.value)}
            >
              {assetAccounts.map((account) => (
                <option key={account.id} value={account.id}>
                  {account.name}
                </option>
              ))}
            </select>
          </label>
        }
      >
        <InvoiceTable
          invoices={billing.invoices}
          privacy={privacy}
          onPay={pay}
          disabled={busy || !accountId}
        />
      </Card>
    </div>
  );
}
