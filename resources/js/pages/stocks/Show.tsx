import { usePage, usePoll } from '@inertiajs/react';

import Change from '../../components/Change';
import LiveQuote from '../../components/LiveQuote';
import OrderForm from '../../components/OrderForm';
import WatchButton from '../../components/WatchButton';
import { formatPrice, formatWhole } from '../../format';
import AppLayout from '../../layouts/AppLayout';
import type { DailyPrice, Quote, Stock } from '../../types/models';

interface Props {
    stock: Stock;
    prices: DailyPrice[];
    watched: boolean;
    cash: number;
    sellable: number;
    quote: Quote | null;
}

const taipei = new Intl.DateTimeFormat('en-US', {
    timeZone: 'Asia/Taipei',
    weekday: 'short',
    hour: 'numeric',
    minute: 'numeric',
    hourCycle: 'h23',
});

/** Whether the market may be trading, until just after the 13:30 close. Holidays aren't known here. */
function marketMayBeOpen() {
    const now = Object.fromEntries(taipei.formatToParts(new Date()).map(({ type, value }) => [type, value]));
    const minutes = Number(now.hour) * 60 + Number(now.minute);

    return now.weekday !== 'Sat' && now.weekday !== 'Sun' && minutes >= 9 * 60 && minutes <= 13 * 60 + 31;
}

export default function Show({ stock, prices, watched, cash, sellable, quote }: Props) {
    const { live } = usePage().props;

    usePoll(5000, { only: ['quote'], onBefore: marketMayBeOpen }, { autoStart: live });

    return (
        <AppLayout
            title={
                <span className="flex items-center gap-3">
                    {stock.name} {stock.code}
                    <WatchButton stock={stock} watched={watched} />
                </span>
            }
        >
            <div className="grid items-start gap-6 lg:grid-cols-[1fr_20rem]">
                <section className="flex min-w-0 flex-col gap-4">
                    {quote && <LiveQuote quote={quote} />}
                    <h2 className="font-semibold">最近的股價</h2>
                    {prices.length === 0 ? (
                        <p className="text-sm text-zinc-600">還沒有成交價。</p>
                    ) : (
                        <div className="overflow-x-auto rounded-lg border border-zinc-200 bg-white">
                            <table className="w-full text-sm whitespace-nowrap tabular-nums">
                                <thead className="border-b border-zinc-200 text-left text-zinc-600">
                                    <tr>
                                        <th className="px-4 py-3 font-medium">日期</th>
                                        <th className="px-4 py-3 text-right font-medium">開盤</th>
                                        <th className="px-4 py-3 text-right font-medium">最高</th>
                                        <th className="px-4 py-3 text-right font-medium">最低</th>
                                        <th className="px-4 py-3 text-right font-medium">收盤</th>
                                        <th className="px-4 py-3 text-right font-medium">漲跌</th>
                                        <th className="px-4 py-3 text-right font-medium">成交張數</th>
                                    </tr>
                                </thead>
                                <tbody className="divide-y divide-zinc-100">
                                    {prices.map((price) => (
                                        <tr key={price.id}>
                                            <td className="px-4 py-3">{price.date}</td>
                                            <td className="px-4 py-3 text-right">{formatPrice(price.open)}</td>
                                            <td className="px-4 py-3 text-right">{formatPrice(price.high)}</td>
                                            <td className="px-4 py-3 text-right">{formatPrice(price.low)}</td>
                                            <td className="px-4 py-3 text-right">{formatPrice(price.close)}</td>
                                            <td className="px-4 py-3 text-right">
                                                <Change value={Number(price.change)} format={formatPrice} />
                                            </td>
                                            <td className="px-4 py-3 text-right">
                                                {formatWhole(Math.floor(price.volume / 1000))}
                                            </td>
                                        </tr>
                                    ))}
                                </tbody>
                            </table>
                        </div>
                    )}
                </section>
                <OrderForm
                    stock={stock}
                    lastPrice={quote?.last_price ?? prices[0]?.close}
                    cash={cash}
                    sellable={sellable}
                />
            </div>
        </AppLayout>
    );
}
