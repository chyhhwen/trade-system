import { formatPercent, formatPrice, formatWhole } from '../format';
import type { Level, Quote } from '../types/models';
import Change from './Change';

const clock = new Intl.DateTimeFormat('zh-TW', {
    timeZone: 'Asia/Taipei',
    hour: '2-digit',
    minute: '2-digit',
    second: '2-digit',
    hourCycle: 'h23',
});

export default function LiveQuote({ quote }: { quote: Quote }) {
    const prices = [
        ['開盤', quote.open_price],
        ['最高', quote.high_price],
        ['最低', quote.low_price],
        ['參考價', quote.reference_price],
    ];

    return (
        <section className="flex flex-col gap-4 rounded-lg border border-zinc-200 bg-white p-6">
            <div className="flex flex-wrap items-baseline justify-between gap-2">
                <h2 className="font-semibold">即時行情</h2>
                <p className="text-sm text-zinc-600 tabular-nums">
                    {quote.date}
                    {quote.last_updated && ` ${clock.format(new Date(quote.last_updated))}`}
                    {quote.is_close && '・已收盤'}
                </p>
            </div>
            <div className="flex flex-wrap items-baseline gap-x-4 gap-y-1 tabular-nums">
                <span className="text-3xl font-semibold">
                    {quote.last_price ? formatPrice(quote.last_price) : '還沒成交'}
                </span>
                {quote.change && <Change value={Number(quote.change)} format={formatPrice} />}
                {quote.change_percent && <Change value={Number(quote.change_percent)} format={formatPercent} />}
                <span className="text-sm text-zinc-600">
                    成交 {formatWhole(Math.floor((quote.total?.trade_volume ?? 0) / 1000))} 張
                </span>
            </div>
            <dl className="grid grid-cols-2 gap-x-6 gap-y-2 text-sm sm:grid-cols-4">
                {prices.map(([label, price]) => (
                    <div key={label} className="flex justify-between gap-2">
                        <dt className="text-zinc-600">{label}</dt>
                        <dd className="tabular-nums">{price ? formatPrice(price) : '—'}</dd>
                    </div>
                ))}
            </dl>
            <OrderBook bids={quote.bids} asks={quote.asks} />
        </section>
    );
}

/** The five best prices on each side, as Taiwanese quote boards show them. */
function OrderBook({ bids, asks }: { bids: Level[]; asks: Level[] }) {
    const rows = Array.from({ length: Math.max(bids.length, asks.length) }, (_, index) => ({
        bid: bids[index],
        ask: asks[index],
    }));

    if (rows.length === 0) {
        return null;
    }

    return (
        <table className="w-full text-sm tabular-nums">
            <thead className="text-zinc-600">
                <tr>
                    <th className="py-1 text-right font-medium">委買張數</th>
                    <th className="py-1 text-right font-medium">委買價</th>
                    <th className="py-1 text-right font-medium">委賣價</th>
                    <th className="py-1 text-right font-medium">委賣張數</th>
                </tr>
            </thead>
            <tbody>
                {rows.map(({ bid, ask }) => (
                    <tr key={`${bid?.price}-${ask?.price}`}>
                        <td className="py-1 text-right">{bid && formatWhole(bid.size / 1000)}</td>
                        <td className="py-1 text-right">{bid && formatPrice(bid.price)}</td>
                        <td className="py-1 text-right">{ask && formatPrice(ask.price)}</td>
                        <td className="py-1 text-right">{ask && formatWhole(ask.size / 1000)}</td>
                    </tr>
                ))}
            </tbody>
        </table>
    );
}
