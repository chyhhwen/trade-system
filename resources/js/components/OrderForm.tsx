import { Form, usePage } from '@inertiajs/react';
import { useEffect, useRef, useState } from 'react';

import { currencies, fieldPrice, formatMoney, formatPrice, formatWhole } from '../format';
import type { Market, OrderPreview, Side, Stock } from '../types/models';
import { buttonClass } from '../ui';
import { MinusIcon, PlusIcon } from './icons';
import SegmentedControl from './SegmentedControl';
import SubmitButton from './SubmitButton';
import TextField from './TextField';

interface Props {
    stock: Stock;
    /** The limit as typed, which the order book can also fill in. */
    price: string;
    onPriceChange: (price: string) => void;
    cash: number;
    sellable: number;
}

const sides = [
    { value: 'buy', label: '買進', tone: 'buy' },
    { value: 'sell', label: '賣出', tone: 'sell' },
] as const;

const LOT = 1000;
const MAX_SHARES = 499_000;

/** What the quantity steps by: a board lot in Taiwan, and a share in the US, where any number trades. */
const steps: Record<Market, { shares: number; labels: [string, string] }> = {
    tw: { shares: LOT, labels: ['少 1 張', '多 1 張'] },
    us: { shares: 1, labels: ['少 1 股', '多 1 股'] },
};

export default function OrderForm({ stock, price, onPriceChange, cash, sellable }: Props) {
    const { market } = stock;
    const step = steps[market];
    const currency = currencies[market];
    const [preview, setPreview] = useState<OrderPreview>();
    const [returned, setReturned] = useState(false);
    const [side, setSide] = useState<Side>('buy');
    const [quantity, setQuantity] = useState(String(step.shares));
    const editor = useRef<HTMLDivElement>(null);

    // Coming back from the confirmation puts focus where it left.
    useEffect(() => {
        if (returned && !preview) {
            editor.current?.querySelector<HTMLButtonElement>('button[type="submit"]')?.focus();
        }
    }, [returned, preview]);

    const shares = /^\d+$/.test(quantity.trim()) ? Number(quantity) : null;
    const charges = estimate(stock, side, price, quantity);
    // The server says the same when the order is checked, but it helps to see it before.
    const short =
        side === 'buy' ? charges !== undefined && charges.amount + charges.fee > cash : (shares ?? 0) > sellable;
    const lots =
        shares === null || shares === 0 || market === 'us'
            ? null
            : shares < LOT
              ? '零股'
              : shares % LOT === 0
                ? `${formatWhole(shares / LOT)} 張`
                : '超過 1,000 股時要是 1,000 的倍數';

    return (
        <section className="card flex flex-col p-5 sm:p-6">
            {/* Hidden rather than removed, so going back keeps what was typed. */}
            <div ref={editor} hidden={preview !== undefined} className={returned ? 'animate-enter-back' : undefined}>
                <h2 className="mb-4 text-xl font-bold tracking-[-0.01em]">下單</h2>
                <Form
                    action="/order-previews"
                    method="post"
                    options={{ preserveScroll: true }}
                    onSuccess={({ flash }) => setPreview(flash.preview)}
                    className="flex flex-col gap-4"
                >
                    {({ errors, processing }) => (
                        <>
                            <input type="hidden" name="stock_id" value={stock.id} />
                            <SegmentedControl
                                label="買進或賣出"
                                name="side"
                                segments={[...sides]}
                                value={side}
                                onChange={setSide}
                            />
                            {errors.side && <p className="text-[0.8125rem] text-danger">{errors.side}</p>}
                            <TextField
                                label={`限價（${currency}）`}
                                name="price"
                                inputMode="decimal"
                                autoComplete="off"
                                value={price}
                                onChange={(event) => onPriceChange(event.target.value)}
                                required
                                error={errors.price}
                                after={
                                    <Stepper
                                        labels={['降一檔', '升一檔']}
                                        down={stepPrice(stock, price, -1)}
                                        up={stepPrice(stock, price, 1)}
                                        onStep={onPriceChange}
                                    />
                                }
                            />
                            <TextField
                                label={market === 'us' ? '股數' : '股數（1 張 = 1,000 股）'}
                                name="quantity"
                                inputMode="numeric"
                                autoComplete="off"
                                value={quantity}
                                onChange={(event) => setQuantity(event.target.value)}
                                required
                                error={errors.quantity}
                                after={
                                    <Stepper
                                        labels={step.labels}
                                        down={
                                            shares !== null && shares > step.shares
                                                ? String(Math.ceil(shares / step.shares) * step.shares - step.shares)
                                                : null
                                        }
                                        up={
                                            shares === null || shares < MAX_SHARES
                                                ? String(
                                                      Math.min(
                                                          Math.floor((shares ?? 0) / step.shares) * step.shares +
                                                              step.shares,
                                                          MAX_SHARES,
                                                      ),
                                                  )
                                                : null
                                        }
                                        onStep={setQuantity}
                                    />
                                }
                            />
                            {lots && !errors.quantity && (
                                <p
                                    className={`-mt-2 text-[0.8125rem] ${shares !== null && shares > LOT && shares % LOT !== 0 ? 'text-danger' : 'text-secondary'}`}
                                >
                                    {lots}
                                </p>
                            )}
                            <Estimate side={side} charges={charges} market={market} />
                            <p className={`text-[0.8125rem] ${short ? 'text-danger' : 'text-secondary'}`}>
                                {side === 'buy'
                                    ? `可用現金 ${formatMoney(cash, market)} ${currency}${short ? '，不夠支付' : ''}`
                                    : `可賣 ${formatWhole(sellable)} 股${short ? '，不夠賣出' : ''}`}
                            </p>
                            <SubmitButton processing={processing} tone={side}>
                                下一步：確認
                            </SubmitButton>
                        </>
                    )}
                </Form>
            </div>
            {preview && (
                <OrderConfirmation
                    stock={stock}
                    preview={preview}
                    onEdit={() => {
                        setPreview(undefined);
                        setReturned(true);
                    }}
                />
            )}
        </section>
    );
}

interface StepperProps {
    labels: [string, string];
    /** What each button changes the value to, or `null` when it can't go that way. */
    down: string | null;
    up: string | null;
    onStep: (value: string) => void;
}

function Stepper({ labels, down, up, onStep }: StepperProps) {
    return (
        <div className="flex shrink-0 items-center gap-0.5 pr-1">
            {[down, up].map((value, index) => (
                <button
                    key={labels[index]}
                    type="button"
                    aria-label={labels[index]}
                    title={labels[index]}
                    disabled={value === null}
                    onClick={() => value !== null && onStep(value)}
                    className="pressable inline-flex size-9 cursor-pointer items-center justify-center rounded-lg text-lg text-label hover:bg-fill-strong disabled:cursor-not-allowed disabled:opacity-30"
                >
                    {index === 0 ? <MinusIcon /> : <PlusIcon />}
                </button>
            ))}
        </div>
    );
}

/** The exchange's price step at `cents`, as `Stock::tick` in src/models/stock.rs works it out. */
function tick(stock: Stock, cents: number) {
    const dollars = Math.floor(cents / 100);

    if (stock.market === 'us') {
        return 1;
    }

    if (stock.kind === 'etf') {
        return dollars < 50 ? 1 : 5;
    }

    return dollars < 10 ? 1 : dollars < 50 ? 5 : dollars < 100 ? 10 : dollars < 500 ? 50 : dollars < 1000 ? 100 : 500;
}

function toCents(price: string) {
    const digits = /^(\d+)(?:\.(\d{1,2}))?$/.exec(price.trim());

    return digits ? Number(digits[1]) * 100 + Number((digits[2] ?? '').padEnd(2, '0')) : null;
}

/** The next price a step up or down the exchange's ticks, or `null` when there isn't one. */
function stepPrice(stock: Stock, price: string, direction: 1 | -1) {
    const cents = toCents(price);

    if (cents === null) {
        return null;
    }

    if (direction > 0) {
        const step = tick(stock, cents);

        return fieldPrice((Math.floor(cents / step) * step + step) / 100);
    }

    // Below a boundary the smaller step applies, so 10.00 steps down to 9.99.
    const step = tick(stock, Math.max(cents - 1, 0));
    const next = Math.ceil(cents / step) * step - step;

    return next > 0 ? fieldPrice(next / 100) : null;
}

interface Charges {
    amount: number;
    fee: number;
    tax: number;
}

/**
 * Works out the charges in the market's money as `Stock::charges` in src/models/stock.rs does, so the estimate matches
 * the confirmation, or nothing while the form doesn't hold a price and a quantity.
 */
function estimate(stock: Stock, side: Side, price: string, quantity: string): Charges | undefined {
    const cents = toCents(price);
    const shares = /^\d+$/.test(quantity.trim()) ? Number(quantity) : 0;

    if (cents === null || shares === 0) {
        return undefined;
    }

    if (stock.market === 'us') {
        return { amount: cents * shares, fee: 0, tax: 0 };
    }

    // Counting in hundredths of a dollar keeps the sums exact.
    const amount = Math.floor((cents * shares) / 100);

    return {
        amount,
        fee: Math.max(Math.floor((amount * 1425) / 1_000_000), shares < LOT ? 1 : 20),
        tax: side === 'sell' ? Math.floor((amount * (stock.kind === 'etf' ? 1 : 3)) / 1000) : 0,
    };
}

function Estimate({ side, charges, market }: { side: Side; charges?: Charges; market: Market }) {
    const isBuy = side === 'buy';

    return (
        <div className="flex flex-col gap-0.5 rounded-xl bg-surface-2 px-4 py-3">
            <div className="flex items-baseline justify-between gap-4">
                <span className="text-[0.8125rem] text-secondary">{isBuy ? '預估支付' : '預估收入'}</span>
                <span className="text-lg font-semibold tabular-nums">
                    {charges
                        ? `${formatMoney(isBuy ? charges.amount + charges.fee : charges.amount - charges.fee - charges.tax, market)} ${currencies[market]}`
                        : '–'}
                </span>
            </div>
            {charges && (
                <p className="text-xs text-secondary">
                    {market === 'us'
                        ? '美股免手續費，也沒有證交稅'
                        : isBuy
                          ? `含手續費 ${formatWhole(charges.fee)} 元`
                          : `已扣手續費 ${formatWhole(charges.fee)} 元、證交稅 ${formatWhole(charges.tax)} 元`}
                </p>
            )}
        </div>
    );
}

interface ConfirmationProps {
    stock: Stock;
    preview: OrderPreview;
    onEdit: () => void;
}

function OrderConfirmation({ stock, preview, onEdit }: ConfirmationProps) {
    const { live } = usePage().props;
    const heading = useRef<HTMLHeadingElement>(null);
    const { amount, fee, tax } = preview;
    const isBuy = preview.side === 'buy';
    const isUs = stock.market === 'us';
    const currency = currencies[stock.market];
    const money = (value: number) => `${formatMoney(value, stock.market)} ${currency}`;

    useEffect(() => heading.current?.focus(), []);

    const rows = [
        ['股票', `${stock.name} ${stock.code}`],
        ['買賣', isBuy ? '買進' : '賣出'],
        ['限價', `${formatPrice(preview.price)} ${currency}`],
        ['股數', `${formatWhole(preview.quantity)} 股`],
        ['金額', money(amount)],
        ['手續費', money(fee)],
        ...(isUs ? [] : [['證交稅', money(tax)]]),
        ['撮合日', isUs ? `${preview.trade_date}（美東時間）` : preview.trade_date],
    ];
    const total = isBuy ? ['最多支付', amount + fee] : ['最少收入', amount - fee - tax];

    return (
        <div className="flex animate-enter-forward flex-col gap-4">
            <h2 ref={heading} tabIndex={-1} className="text-xl font-bold tracking-[-0.01em] outline-none">
                確認委託
            </h2>
            <Form action="/orders" method="post" className="flex flex-col gap-4">
                {({ errors, processing }) => (
                    <>
                        <input type="hidden" name="stock_id" value={preview.stock_id} />
                        <input type="hidden" name="side" value={preview.side} />
                        <input type="hidden" name="price" value={preview.price} />
                        <input type="hidden" name="quantity" value={preview.quantity} />
                        <dl className="flex flex-col text-[0.9375rem]">
                            {rows.map(([label, value]) => (
                                <div
                                    key={label}
                                    className="flex items-baseline justify-between gap-4 border-b border-separator py-2"
                                >
                                    <dt className="text-secondary">{label}</dt>
                                    <dd className="text-right tabular-nums">{value}</dd>
                                </div>
                            ))}
                            <div className="flex items-baseline justify-between gap-4 pt-3">
                                <dt className="font-semibold">{total[0]}</dt>
                                <dd className="text-right text-xl font-bold tabular-nums">{money(Number(total[1]))}</dd>
                            </div>
                        </dl>
                        <p className="text-[0.8125rem] leading-relaxed text-secondary">
                            {isUs
                                ? '美股收盤後（台灣隔天早上）用當天的開盤、最高、最低價決定有沒有成交。沒成交就失效，不會留到隔天。'
                                : live
                                  ? '盤中照即時行情撮合：價格對得上就馬上成交，不然先掛著，等成交價碰到限價再成交。零股每分鐘撮合一次，要等下一次。收盤還沒成交就失效，不會留到隔天。'
                                  : '收盤後用當天的開盤、最高、最低價決定有沒有成交。沒成交就失效，不會留到隔天。'}
                        </p>
                        {Object.values(errors).map((message) => (
                            <p key={message} role="alert" className="text-[0.8125rem] text-danger">
                                {message}
                            </p>
                        ))}
                        <SubmitButton processing={processing} tone={isBuy ? 'buy' : 'sell'}>
                            {isBuy ? '確認買進' : '確認賣出'}
                        </SubmitButton>
                        <button type="button" onClick={onEdit} className={buttonClass({ tone: 'plain', block: true })}>
                            返回修改
                        </button>
                    </>
                )}
            </Form>
        </div>
    );
}
