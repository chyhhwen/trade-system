import { Link } from '@inertiajs/react';

import { formatMoney, formatPrice, formatWhole } from '../format';
import type { Order } from '../types/models';
import { buttonClass, table } from '../ui';

interface Props {
    orders: Order[];
    /** The next session that hasn't opened. Orders for it can still be cancelled. */
    tradeDate: string;
}

const sides = { buy: '買進', sell: '賣出' };

const statuses = {
    pending: { label: '等待撮合', className: 'bg-accent-fill/12 text-accent' },
    filled: { label: '已成交', className: 'bg-fill text-label' },
    expired: { label: '未成交', className: 'text-secondary' },
    cancelled: { label: '已取消', className: 'text-secondary' },
};

export default function OrderTable({ orders, tradeDate }: Props) {
    return (
        <div className="card overflow-x-auto">
            <table className="w-full text-[0.9375rem] whitespace-nowrap tabular-nums">
                <thead className={table.head}>
                    <tr>
                        <th className={`${table.th} hidden sm:table-cell`}>撮合日</th>
                        <th className={table.th}>股票</th>
                        <th className={`${table.th} hidden sm:table-cell`}>買賣</th>
                        <th className={`${table.th} text-right`}>限價</th>
                        <th className={`${table.th} hidden text-right sm:table-cell`}>股數</th>
                        <th className={table.th}>狀態</th>
                        <th className={`${table.th} hidden text-right md:table-cell`}>成交價</th>
                        <th className={`${table.th} hidden text-right md:table-cell`}>手續費與稅</th>
                    </tr>
                </thead>
                <tbody>
                    {orders.map((order) => {
                        const status = statuses[order.status];
                        const sideColor = order.side === 'buy' ? 'text-up' : 'text-down';

                        return (
                            <tr key={order.id} className={table.row}>
                                <td className={`${table.td} hidden text-secondary sm:table-cell`}>
                                    {order.settled_on ?? order.trade_date}
                                </td>
                                <td className={`${table.td} ${table.name}`}>
                                    <Link
                                        href={`/stocks/${order.stock.code}`}
                                        className="font-medium underline-offset-4 hover:underline"
                                    >
                                        {order.stock.name}
                                    </Link>{' '}
                                    <span className="text-secondary max-sm:hidden">{order.stock.code}</span>
                                    {/* On a phone the side and details share a line that breaks only between them. */}
                                    <span className="flex flex-wrap text-[0.8125rem] whitespace-nowrap text-secondary sm:hidden">
                                        <span>
                                            <span className={`font-medium ${sideColor}`}>{sides[order.side]}</span>・
                                        </span>
                                        <span>{order.stock.code}・</span>
                                        <span>{order.settled_on ?? order.trade_date}・</span>
                                        <span>{formatWhole(order.quantity)} 股</span>
                                    </span>
                                </td>
                                <td className={`${table.td} hidden font-medium sm:table-cell ${sideColor}`}>
                                    {sides[order.side]}
                                </td>
                                <td className={`${table.td} text-right`}>{formatPrice(order.price)}</td>
                                <td className={`${table.td} hidden text-right sm:table-cell`}>
                                    {formatWhole(order.quantity)}
                                </td>
                                <td className={table.td}>
                                    {/* The cancel button sits beside the state it ends, and drops under it on a phone. */}
                                    <span className="flex flex-wrap items-center gap-x-2 gap-y-1.5">
                                        <span
                                            className={`inline-flex rounded-full px-2.5 py-0.5 text-[0.8125rem] font-medium ${status.className}`}
                                        >
                                            {status.label}
                                        </span>
                                        {order.status === 'pending' && order.trade_date >= tradeDate && (
                                            <Link
                                                href={`/orders/${order.id}`}
                                                method="delete"
                                                as="button"
                                                preserveScroll
                                                aria-label={`取消 ${order.stock.name} 的委託`}
                                                className={buttonClass({ tone: 'destructive', size: 'xs' })}
                                            >
                                                取消
                                            </Link>
                                        )}
                                    </span>
                                </td>
                                <td className={`${table.td} hidden text-right md:table-cell`}>
                                    {order.filled_price ? formatPrice(order.filled_price) : '–'}
                                </td>
                                <td className={`${table.td} hidden text-right md:table-cell`}>
                                    {order.filled_price ? formatMoney(order.fee + order.tax, order.stock.market) : '–'}
                                </td>
                            </tr>
                        );
                    })}
                </tbody>
            </table>
        </div>
    );
}
