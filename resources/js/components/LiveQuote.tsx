import type { ReactNode } from 'react';

import { formatPrice, formatWhole } from '../format';
import type { Level, Quote } from '../types/models';

const clock = new Intl.DateTimeFormat('zh-TW', {
    timeZone: 'Asia/Taipei',
    hour: '2-digit',
    minute: '2-digit',
    second: '2-digit',
    hourCycle: 'h23',
});

interface Props {
    quote: Quote;
    /** Fills the order form's limit with a price from the book. */
    onPickPrice: (price: string) => void;
}

/** Red above the reference price and green below it, as quote boards color prices. */
function inkFor(price: string | null, reference: number | null) {
    if (!price || reference === null || Number(price) === reference) {
        return '';
    }

    return Number(price) > reference ? 'text-up' : 'text-down';
}

export default function LiveQuote({ quote, onPickPrice }: Props) {
    const reference = quote.reference_price ? Number(quote.reference_price) : null;
    const prices = [
        ['開盤', quote.open_price],
        ['最高', quote.high_price],
        ['最低', quote.low_price],
    ] as const;

    return (
        <section aria-labelledby="book" className="card flex flex-col gap-5 p-5 sm:p-6">
            <div className="flex flex-wrap items-baseline justify-between gap-x-4 gap-y-1">
                <h2 id="book" className="text-xl font-bold tracking-[-0.01em]">
                    五檔報價
                </h2>
                <p className="text-[0.8125rem] text-secondary tabular-nums">
                    {quote.is_close
                        ? `${quote.date} 已收盤`
                        : quote.last_updated
                          ? `${clock.format(new Date(quote.last_updated))} 更新`
                          : quote.date}
                </p>
            </div>
            <dl className="grid grid-cols-2 gap-x-6 gap-y-3 sm:grid-cols-5">
                {prices.map(([label, price]) => (
                    <Stat key={label} label={label}>
                        <span className={inkFor(price, reference)}>{price ? formatPrice(price) : '–'}</span>
                    </Stat>
                ))}
                <Stat label="參考價">{quote.reference_price ? formatPrice(quote.reference_price) : '–'}</Stat>
                <Stat label="成交量">{formatWhole(Math.floor((quote.total?.trade_volume ?? 0) / 1000))} 張</Stat>
            </dl>
            <OrderBook bids={quote.bids} asks={quote.asks} reference={reference} onPick={onPickPrice} />
        </section>
    );
}

function Stat({ label, children }: { label: string; children: ReactNode }) {
    return (
        <div className="flex items-baseline justify-between gap-2 sm:flex-col sm:justify-start sm:gap-0.5">
            <dt className="text-[0.8125rem] text-secondary">{label}</dt>
            <dd className="text-[0.9375rem] font-semibold tabular-nums">{children}</dd>
        </div>
    );
}

interface BookProps {
    bids: Level[];
    asks: Level[];
    reference: number | null;
    onPick: (price: string) => void;
}

/** The five best prices on each side, as Taiwanese quote boards show them. Pressing one makes it the order's limit. */
function OrderBook({ bids, asks, reference, onPick }: BookProps) {
    if (bids.length === 0 && asks.length === 0) {
        return <p className="text-[0.9375rem] text-secondary">現在沒有人掛委買或委賣。</p>;
    }

    const deepest = Math.max(1, ...bids.map((level) => level.size), ...asks.map((level) => level.size));

    return (
        <div className="flex flex-col gap-2">
            <div className="grid grid-cols-2 gap-3">
                <BookSide side="bid" levels={bids} deepest={deepest} reference={reference} onPick={onPick} />
                <BookSide side="ask" levels={asks} deepest={deepest} reference={reference} onPick={onPick} />
            </div>
            <p className="text-[0.8125rem] text-secondary">按一下價格，就會填進下單的限價。</p>
        </div>
    );
}

interface SideProps {
    side: 'bid' | 'ask';
    levels: Level[];
    /** The largest size on either side, which fills a whole row. */
    deepest: number;
    reference: number | null;
    onPick: (price: string) => void;
}

function BookSide({ side, levels, deepest, reference, onPick }: SideProps) {
    const isBid = side === 'bid';
    const name = isBid ? '委買' : '委賣';

    return (
        <div className="flex min-w-0 flex-col">
            <div
                className={`flex justify-between px-2.5 pb-1.5 text-xs font-medium text-secondary ${isBid ? '' : 'flex-row-reverse'}`}
            >
                <span>張數</span>
                <span>{name}價</span>
            </div>
            <ul className="flex flex-col gap-0.5">
                {levels.map((level) => {
                    const lots = formatWhole(level.size / 1000);

                    return (
                        <li key={level.price}>
                            <button
                                type="button"
                                aria-label={`${name} ${formatPrice(level.price)} 元，${lots} 張，填入限價`}
                                onClick={() => onPick(level.price)}
                                className={`pressable relative flex h-9 w-full cursor-pointer items-center justify-between overflow-hidden rounded-lg px-2.5 text-[0.9375rem] tabular-nums hover:bg-fill ${isBid ? '' : 'flex-row-reverse'}`}
                            >
                                <span
                                    aria-hidden
                                    className={`absolute inset-y-1 ${isBid ? 'right-0 rounded-l-md bg-up/12' : 'left-0 rounded-r-md bg-down/12'}`}
                                    style={{ width: `${(level.size / deepest) * 100}%` }}
                                />
                                <span className="relative text-secondary">{lots}</span>
                                <span className={`relative font-semibold ${inkFor(level.price, reference)}`}>
                                    {formatPrice(level.price)}
                                </span>
                            </button>
                        </li>
                    );
                })}
            </ul>
        </div>
    );
}
