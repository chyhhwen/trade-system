import { Form, Link } from '@inertiajs/react';

import Change from '../../components/Change';
import Pagination from '../../components/Pagination';
import SubmitButton from '../../components/SubmitButton';
import WatchButton from '../../components/WatchButton';
import { formatPercent, formatPrice, formatWhole } from '../../format';
import AppLayout from '../../layouts/AppLayout';
import type { Paginated, QuotedStock } from '../../types/models';

interface Props {
    stocks: Paginated<QuotedStock>;
    filters: { q: string; watched: boolean };
    watched: number[];
}

export default function Index({ stocks, filters, watched }: Props) {
    return (
        <AppLayout title={filters.watched ? '自選' : '股票'}>
            <Form action="/stocks" method="get" className="flex gap-2">
                {({ processing }) => (
                    <>
                        {filters.watched && <input type="hidden" name="watched" value="true" />}
                        <input
                            type="search"
                            name="q"
                            aria-label="搜尋股票"
                            placeholder="代號或名稱"
                            defaultValue={filters.q}
                            className="w-full max-w-xs rounded-md border border-zinc-300 bg-white px-3 py-2 text-sm outline-none focus:border-zinc-900"
                        />
                        <SubmitButton processing={processing}>搜尋</SubmitButton>
                    </>
                )}
            </Form>
            {stocks.data.length === 0 ? (
                <p className="text-sm text-zinc-600">
                    {filters.watched && !filters.q ? '還沒有自選股，到「股票」頁按 ☆ 加入。' : '找不到符合的股票。'}
                </p>
            ) : (
                <div className="overflow-x-auto rounded-lg border border-zinc-200 bg-white">
                    <table className="w-full text-sm whitespace-nowrap tabular-nums">
                        <thead className="border-b border-zinc-200 text-left text-zinc-600">
                            <tr>
                                <th className="py-3 pl-4">
                                    <span className="sr-only">自選</span>
                                </th>
                                <th className="px-4 py-3 font-medium">股票</th>
                                <th className="px-4 py-3 text-right font-medium">收盤價</th>
                                <th className="px-4 py-3 text-right font-medium">漲跌</th>
                                <th className="px-4 py-3 text-right font-medium">漲跌幅</th>
                                <th className="px-4 py-3 text-right font-medium">成交張數</th>
                                <th className="px-4 py-3 font-medium">日期</th>
                            </tr>
                        </thead>
                        <tbody className="divide-y divide-zinc-100">
                            {stocks.data.map((stock) => (
                                <StockRow key={stock.id} stock={stock} watched={watched.includes(stock.id)} />
                            ))}
                        </tbody>
                    </table>
                </div>
            )}
            <Pagination page={stocks} />
        </AppLayout>
    );
}

function StockRow({ stock, watched }: { stock: QuotedStock; watched: boolean }) {
    const price = stock.latest_price;
    const change = Number(price?.change);

    return (
        <tr>
            <td className="py-3 pl-4">
                <WatchButton stock={stock} watched={watched} />
            </td>
            <td className="px-4 py-3">
                <Link href={`/stocks/${stock.code}`} className="underline underline-offset-4">
                    {stock.name}
                </Link>{' '}
                <span className="text-zinc-600">{stock.code}</span>
            </td>
            {price ? (
                <>
                    <td className="px-4 py-3 text-right">{formatPrice(price.close)}</td>
                    <td className="px-4 py-3 text-right">
                        <Change value={change} format={formatPrice} />
                    </td>
                    <td className="px-4 py-3 text-right">
                        <Change value={(change / (Number(price.close) - change)) * 100} format={formatPercent} />
                    </td>
                    <td className="px-4 py-3 text-right">{formatWhole(Math.floor(price.volume / 1000))}</td>
                    <td className="px-4 py-3">{price.date}</td>
                </>
            ) : (
                <td colSpan={5} className="px-4 py-3 text-right text-zinc-600">
                    還沒有成交價
                </td>
            )}
        </tr>
    );
}
