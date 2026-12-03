import { Link } from '@inertiajs/react';

import { formatPrice, formatWhole } from '../format';
import type { Order } from '../types/models';

interface Props {
    orders: Order[];
    /** The next session that hasn't opened. Orders for it can still be cancelled. */
    tradeDate: string;
}

const sides = { buy: '買進', sell: '賣出' };

const statuses = { pending: '等待撮合', filled: '已成交', expired: '未成交', cancelled: '已取消' };

export default function OrderTable({ orders, tradeDate }: Props) {
    return (
        <div className="overflow-x-auto rounded-lg border border-zinc-200 bg-white">
            <table className="w-full text-sm whitespace-nowrap tabular-nums">
                <thead className="border-b border-zinc-200 text-left text-zinc-600">
                    <tr>
                        <th className="px-4 py-3 font-medium">撮合日</th>
                        <th className="px-4 py-3 font-medium">股票</th>
                        <th className="px-4 py-3 font-medium">買賣</th>
                        <th className="px-4 py-3 text-right font-medium">限價</th>
                        <th className="px-4 py-3 text-right font-medium">股數</th>
                        <th className="px-4 py-3 font-medium">狀態</th>
                        <th className="px-4 py-3 text-right font-medium">成交價</th>
                        <th className="px-4 py-3 text-right font-medium">手續費與稅</th>
                        <th className="px-4 py-3">
                            <span className="sr-only">操作</span>
                        </th>
                    </tr>
                </thead>
                <tbody className="divide-y divide-zinc-100">
                    {orders.map((order) => (
                        <tr key={order.id}>
                            <td className="px-4 py-3">{order.settled_on ?? order.trade_date}</td>
                            <td className="px-4 py-3">
                                <Link href={`/stocks/${order.stock.code}`} className="underline underline-offset-4">
                                    {order.stock.name}
                                </Link>{' '}
                                <span className="text-zinc-600">{order.stock.code}</span>
                            </td>
                            <td className="px-4 py-3">{sides[order.side]}</td>
                            <td className="px-4 py-3 text-right">{formatPrice(order.price)}</td>
                            <td className="px-4 py-3 text-right">{formatWhole(order.quantity)}</td>
                            <td className="px-4 py-3">{statuses[order.status]}</td>
                            <td className="px-4 py-3 text-right">
                                {order.filled_price ? formatPrice(order.filled_price) : '–'}
                            </td>
                            <td className="px-4 py-3 text-right">
                                {order.filled_price ? formatWhole(order.fee + order.tax) : '–'}
                            </td>
                            <td className="px-4 py-3 text-right">
                                {order.status === 'pending' && order.trade_date >= tradeDate && (
                                    <Link
                                        href={`/orders/${order.id}`}
                                        method="delete"
                                        as="button"
                                        preserveScroll
                                        className="cursor-pointer underline underline-offset-4"
                                    >
                                        取消
                                    </Link>
                                )}
                            </td>
                        </tr>
                    ))}
                </tbody>
            </table>
        </div>
    );
}
