import { Form, Link, usePage } from '@inertiajs/react';
import { useState } from 'react';

import Change from '../components/Change';
import MarketSwitch, { marketUrl } from '../components/MarketSwitch';
import OrderTable from '../components/OrderTable';
import SubmitButton from '../components/SubmitButton';
import TextField from '../components/TextField';
import { currencies, formatMoney, formatPercent, formatPrice, formatWhole, inDollars } from '../format';
import AppLayout from '../layouts/AppLayout';
import type { Market, Order, QuotedStock } from '../types/models';
import { buttonClass, table } from '../ui';

interface Position {
    id: number;
    quantity: number;
    cost: number;
    value: number;
    stock: QuotedStock;
}

interface Props {
    /** The market whose account this is. Each has its own cash, in its own money. */
    market: Market;
    cash: number;
    reserved: number;
    value: number;
    /** Cash added after losing some, which the profit leaves out. */
    deposited: number;
    profit: number;
    holdings: Position[];
    orders: Order[];
    tradeDate: string;
}

export default function Dashboard({
    market,
    cash,
    reserved,
    value,
    deposited,
    profit,
    holdings,
    orders,
    tradeDate,
}: Props) {
    const { user } = usePage().props.auth;
    // Undefined until the form first opens, so only closing it moves focus back to the button.
    const [depositing, setDepositing] = useState<boolean>();
    const total = cash + reserved + value;
    // Everything put in, at the start and by deposits, since the profit is counted from there.
    const invested = total - profit;
    const currency = currencies[market];
    const money = (amount: number) => formatMoney(amount, market);

    return (
        <AppLayout
            title="資產"
            subtitle={market === 'us' ? '美股帳戶，用美元計價，和台股的現金分開。' : `歡迎，${user?.name}`}
            accessory={<MarketSwitch market={market} />}
            market={market}
        >
            <section aria-labelledby="total" className="card flex flex-col gap-7 p-6 sm:p-8">
                <div className="flex flex-wrap items-start justify-between gap-x-8 gap-y-5">
                    <div className="flex flex-col gap-1.5">
                        <h2 id="total" className="text-[0.9375rem] font-medium text-secondary">
                            總資產
                        </h2>
                        {/* Deposits have no limit, and a billion doesn't fit a phone at full size. */}
                        <p
                            className={`font-bold tracking-[-0.03em] wrap-anywhere ${money(total).length > 11 ? 'text-3xl sm:text-5xl' : 'text-5xl sm:text-6xl'}`}
                        >
                            {money(total)}
                            <span className="ml-1.5 text-xl font-semibold tracking-normal text-secondary">
                                {currency}
                            </span>
                        </p>
                        <p className="text-[0.9375rem] text-secondary">
                            開始到現在的損益{' '}
                            <Change
                                value={profit}
                                format={money}
                                percent={invested > 0 ? (profit / invested) * 100 : undefined}
                            />
                        </p>
                        {deposited > 0 && (
                            <p className="text-[0.8125rem] text-secondary tabular-nums">
                                本金 {money(invested)} {currency}，含補倉 {money(deposited)} {currency}
                            </p>
                        )}
                    </div>
                    {depositing ? (
                        <DepositForm market={market} onClose={() => setDepositing(false)} />
                    ) : (
                        profit < 0 && (
                            <button
                                type="button"
                                autoFocus={depositing === false}
                                onClick={() => setDepositing(true)}
                                className={buttonClass({ tone: 'tinted', size: 'sm' })}
                            >
                                補倉
                            </button>
                        )
                    )}
                </div>
                <Allocation
                    format={money}
                    parts={[
                        { label: '持股市值', value, color: 'var(--part-1)' },
                        { label: '買進委託保留', value: reserved, color: 'var(--part-2)' },
                        { label: '可用現金', value: cash, color: 'var(--part-3)' },
                    ]}
                />
            </section>

            <section aria-labelledby="holdings" className="flex flex-col gap-3">
                <h2 id="holdings" className="text-xl font-bold tracking-[-0.01em]">
                    持股
                </h2>
                {holdings.length === 0 ? (
                    <div className="card flex flex-col items-start gap-4 p-6">
                        <p className="text-[0.9375rem] text-secondary">
                            還沒有持股。挑一檔股票，下第一張委託練習看看。
                        </p>
                        <Link href={marketUrl('/stocks', market)} className={buttonClass({ size: 'sm' })}>
                            去看股票
                        </Link>
                    </div>
                ) : (
                    <div className="card overflow-x-auto">
                        <table className="w-full text-[0.9375rem] whitespace-nowrap tabular-nums">
                            <thead className={table.head}>
                                <tr>
                                    <th className={table.th}>股票</th>
                                    <th className={`${table.th} hidden text-right sm:table-cell`}>股數</th>
                                    <th className={`${table.th} hidden text-right md:table-cell`}>平均成本</th>
                                    <th className={`${table.th} hidden text-right md:table-cell`}>收盤價</th>
                                    <th className={`${table.th} text-right`}>市值</th>
                                    <th className={`${table.th} text-right`}>損益</th>
                                </tr>
                            </thead>
                            <tbody>
                                {holdings.map((position) => (
                                    <PositionRow key={position.id} position={position} format={money} />
                                ))}
                            </tbody>
                        </table>
                    </div>
                )}
            </section>

            {orders.length > 0 && (
                <section aria-labelledby="pending" className="flex flex-col gap-3">
                    <h2 id="pending" className="text-xl font-bold tracking-[-0.01em]">
                        等待撮合的委託
                    </h2>
                    <OrderTable orders={orders} tradeDate={tradeDate} />
                </section>
            )}
        </AppLayout>
    );
}

/** Adds virtual cash to an account that has lost some. */
function DepositForm({ market, onClose }: { market: Market; onClose: () => void }) {
    // Empty until the user decides, so confirming without an amount adds nothing.
    const [amount, setAmount] = useState('');
    const added = Number(amount);
    const isWhole = Number.isSafeInteger(added) && added > 0;
    const currency = currencies[market];

    return (
        <Form
            action="/deposits"
            method="post"
            options={{ preserveScroll: true }}
            onSuccess={onClose}
            className="flex w-full origin-top-right animate-materialize flex-col gap-4 rounded-xl bg-surface-2 p-4 sm:w-96 sm:p-5"
        >
            {({ errors, processing }) => (
                <>
                    <input type="hidden" name="market" value={market} />
                    <TextField
                        label={`補倉金額（${currency}）`}
                        name="amount"
                        inputMode="numeric"
                        autoComplete="off"
                        autoFocus
                        placeholder="想補多少"
                        value={amount}
                        onChange={(event) => setAmount(event.target.value.replaceAll(',', ''))}
                        required
                        error={errors.amount}
                    />
                    <div className="text-[0.8125rem] leading-relaxed text-secondary">
                        {/* Nothing stops an extra zero, so the amount is shown again with commas. */}
                        {isWhole && (
                            <p>
                                要補 {formatWhole(added)} {currency}。
                            </p>
                        )}
                        {!isWhole && !errors.amount && <p>補多少都可以，沒有上限。</p>}
                        <p>補的錢算本金，虧掉的還是會算在損益裡。</p>
                    </div>
                    <div className="flex gap-2">
                        <SubmitButton processing={processing} block={false}>
                            確認補倉
                        </SubmitButton>
                        <button type="button" onClick={onClose} className={buttonClass({ tone: 'plain' })}>
                            取消
                        </button>
                    </div>
                </>
            )}
        </Form>
    );
}

interface Part {
    label: string;
    value: number;
    color: string;
}

/** One whole split into its parts: a thin bar, with the names and amounts in the legend under it. */
function Allocation({ parts, format }: { parts: Part[]; format: (amount: number) => string }) {
    const total = parts.reduce((sum, part) => sum + part.value, 0);

    if (total <= 0) {
        return null;
    }

    return (
        <div className="flex flex-col gap-4">
            <div aria-hidden className="flex h-2 gap-0.5 overflow-hidden rounded-full">
                {parts
                    .filter((part) => part.value > 0)
                    .map((part) => (
                        <div
                            key={part.label}
                            className="h-full first:rounded-l-full last:rounded-r-full"
                            style={{ flexGrow: part.value, flexBasis: 0, backgroundColor: part.color }}
                        />
                    ))}
            </div>
            <dl className="grid gap-x-6 gap-y-3 sm:grid-cols-3">
                {parts.map((part) => (
                    <div key={part.label} className="flex flex-col gap-0.5">
                        <dt className="flex items-center gap-2 text-[0.8125rem] text-secondary">
                            <span
                                aria-hidden
                                className="size-2.5 rounded-full"
                                style={{ backgroundColor: part.color }}
                            />
                            {part.label}
                        </dt>
                        <dd className="flex flex-wrap items-baseline gap-x-2 pl-[1.125rem] text-lg font-semibold wrap-anywhere">
                            {format(part.value)}
                            <span className="text-[0.8125rem] font-normal text-secondary">
                                {formatPercent((part.value / total) * 100)}
                            </span>
                        </dd>
                    </div>
                ))}
            </dl>
        </div>
    );
}

function PositionRow({ position, format }: { position: Position; format: (amount: number) => string }) {
    const { stock, quantity, cost, value } = position;
    const profit = value - cost;

    return (
        <tr className={`${table.row} relative hover:bg-fill/50`}>
            <td className={`${table.td} ${table.name}`}>
                <Link href={`/stocks/${stock.code}`} className="font-medium after:absolute after:inset-0">
                    {stock.name}
                </Link>{' '}
                <span className="text-secondary max-sm:hidden">{stock.code}</span>
                <span className="block text-[0.8125rem] text-secondary sm:hidden">
                    {stock.code}・{formatWhole(quantity)} 股
                </span>
            </td>
            <td className={`${table.td} hidden text-right sm:table-cell`}>{formatWhole(quantity)}</td>
            <td className={`${table.td} hidden text-right md:table-cell`}>
                {formatPrice(inDollars(cost, stock.market) / quantity)}
            </td>
            <td className={`${table.td} hidden text-right md:table-cell`}>
                {stock.latest_price ? formatPrice(stock.latest_price.close) : '–'}
            </td>
            <td className={`${table.td} text-right font-medium`}>{format(value)}</td>
            <td className={`${table.td} text-right`}>
                <span className="flex flex-col items-end">
                    <Change value={profit} format={format} />
                    <span className="text-[0.8125rem]">
                        <Change value={(profit / cost) * 100} format={formatPercent} />
                    </span>
                </span>
            </td>
        </tr>
    );
}
