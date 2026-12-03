import Change from '../../components/Change';
import OrderForm from '../../components/OrderForm';
import WatchButton from '../../components/WatchButton';
import { formatPrice, formatWhole } from '../../format';
import AppLayout from '../../layouts/AppLayout';
import type { DailyPrice, Stock } from '../../types/models';

interface Props {
    stock: Stock;
    prices: DailyPrice[];
    watched: boolean;
    cash: number;
    sellable: number;
}

export default function Show({ stock, prices, watched, cash, sellable }: Props) {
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
                <OrderForm stock={stock} lastClose={prices[0]?.close} cash={cash} sellable={sellable} />
            </div>
        </AppLayout>
    );
}
