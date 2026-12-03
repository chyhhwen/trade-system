import { Link, usePage } from '@inertiajs/react';

import Change from '../components/Change';
import OrderTable from '../components/OrderTable';
import { formatPercent, formatPrice, formatWhole } from '../format';
import AppLayout from '../layouts/AppLayout';
import type { Order, QuotedStock } from '../types/models';

interface Position {
    id: number;
    quantity: number;
    cost: number;
    value: number;
    stock: QuotedStock;
}

interface Props {
    cash: number;
    reserved: number;
    value: number;
    profit: number;
    holdings: Position[];
    orders: Order[];
    tradeDate: string;
}

export default function Dashboard({ cash, reserved, value, profit, holdings, orders, tradeDate }: Props) {
    const { user } = usePage().props.auth;

    return (
        <AppLayout title={`歡迎，${user?.name}`}>
            <section className="flex flex-col gap-6 rounded-lg border border-zinc-200 bg-white p-6">
                <div className="flex flex-col gap-1">
                    <span className="text-sm text-zinc-600">總資產（元）</span>
                    <span className="text-5xl font-semibold">{formatWhole(cash + reserved + value)}</span>
                    <span className="text-sm text-zinc-600">
                        開始到現在的損益 <Change value={profit} format={formatWhole} />
                    </span>
                </div>
                <dl className="grid gap-4 sm:grid-cols-3">
                    <Figure label="可用現金" value={cash} />
                    <Figure label="買進委託保留" value={reserved} />
                    <Figure label="持股市值" value={value} />
                </dl>
            </section>

            <section className="flex flex-col gap-4">
                <h2 className="font-semibold">持股</h2>
                {holdings.length === 0 ? (
                    <p className="text-sm text-zinc-600">
                        還沒有持股，到
                        <Link href="/stocks" className="underline underline-offset-4">
                            股票
                        </Link>
                        頁選一檔練習。
                    </p>
                ) : (
                    <div className="overflow-x-auto rounded-lg border border-zinc-200 bg-white">
                        <table className="w-full text-sm whitespace-nowrap tabular-nums">
                            <thead className="border-b border-zinc-200 text-left text-zinc-600">
                                <tr>
                                    <th className="px-4 py-3 font-medium">股票</th>
                                    <th className="px-4 py-3 text-right font-medium">股數</th>
                                    <th className="px-4 py-3 text-right font-medium">平均成本</th>
                                    <th className="px-4 py-3 text-right font-medium">收盤價</th>
                                    <th className="px-4 py-3 text-right font-medium">市值</th>
                                    <th className="px-4 py-3 text-right font-medium">損益</th>
                                    <th className="px-4 py-3 text-right font-medium">報酬率</th>
                                </tr>
                            </thead>
                            <tbody className="divide-y divide-zinc-100">
                                {holdings.map((position) => (
                                    <PositionRow key={position.id} position={position} />
                                ))}
                            </tbody>
                        </table>
                    </div>
                )}
            </section>

            {orders.length > 0 && (
                <section className="flex flex-col gap-4">
                    <h2 className="font-semibold">等待撮合的委託</h2>
                    <OrderTable orders={orders} tradeDate={tradeDate} />
                </section>
            )}
        </AppLayout>
    );
}

function Figure({ label, value }: { label: string; value: number }) {
    return (
        <div className="flex flex-col gap-1">
            <dt className="text-sm text-zinc-600">{label}</dt>
            <dd className="text-xl font-semibold">{formatWhole(value)}</dd>
        </div>
    );
}

function PositionRow({ position }: { position: Position }) {
    const { stock, quantity, cost, value } = position;
    const profit = value - cost;

    return (
        <tr>
            <td className="px-4 py-3">
                <Link href={`/stocks/${stock.code}`} className="underline underline-offset-4">
                    {stock.name}
                </Link>{' '}
                <span className="text-zinc-600">{stock.code}</span>
            </td>
            <td className="px-4 py-3 text-right">{formatWhole(quantity)}</td>
            <td className="px-4 py-3 text-right">{formatPrice(cost / quantity)}</td>
            <td className="px-4 py-3 text-right">{stock.latest_price ? formatPrice(stock.latest_price.close) : '–'}</td>
            <td className="px-4 py-3 text-right">{formatWhole(value)}</td>
            <td className="px-4 py-3 text-right">
                <Change value={profit} format={formatWhole} />
            </td>
            <td className="px-4 py-3 text-right">
                <Change value={(profit / cost) * 100} format={formatPercent} />
            </td>
        </tr>
    );
}
