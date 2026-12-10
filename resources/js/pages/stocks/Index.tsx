import { Form, Link } from '@inertiajs/react';

import Change from '../../components/Change';
import { SearchIcon } from '../../components/icons';
import MarketSwitch, { marketUrl } from '../../components/MarketSwitch';
import Pagination from '../../components/Pagination';
import WatchButton from '../../components/WatchButton';
import { formatPercent, formatPrice, formatWhole, volumes } from '../../format';
import AppLayout from '../../layouts/AppLayout';
import type { Market, Paginated, QuotedStock } from '../../types/models';
import { buttonClass, table } from '../../ui';

interface Props {
    stocks: Paginated<QuotedStock>;
    filters: { q: string; watched: boolean; market: Market };
    watched: number[];
}

const listed: Record<Market, string> = { tw: '上市普通股和 ETF', us: '美國掛牌的普通股、ADR 和 ETF' };

export default function Index({ stocks, filters, watched }: Props) {
    const { market } = filters;

    return (
        <AppLayout
            title={filters.watched ? '自選' : '股票'}
            subtitle={
                filters.q
                    ? `符合「${filters.q}」的有 ${formatWhole(stocks.total)} 檔。`
                    : filters.watched
                      ? '你加入自選的股票，照最近一天的成交量排列。'
                      : `${listed[market]} 共 ${formatWhole(stocks.total)} 檔，照最近一天的成交量排列。`
            }
            accessory={<MarketSwitch market={market} />}
            market={market}
        >
            <Form action="/stocks" method="get" className="flex gap-2" role="search">
                {({ processing }) => (
                    <>
                        {filters.watched && <input type="hidden" name="watched" value="true" />}
                        {market === 'us' && <input type="hidden" name="market" value="us" />}
                        <div className="flex h-11 w-full max-w-sm items-center gap-2 rounded-xl bg-fill px-3.5 text-secondary transition-shadow focus-within:ring-2 focus-within:ring-accent">
                            <SearchIcon className="shrink-0 text-lg" />
                            <input
                                type="search"
                                name="q"
                                aria-label="搜尋股票"
                                placeholder="代號或名稱"
                                defaultValue={filters.q}
                                className="h-full w-full min-w-0 bg-transparent text-[0.9375rem] text-label outline-none placeholder:text-secondary"
                            />
                        </div>
                        <button type="submit" disabled={processing} className={buttonClass({ tone: 'tinted' })}>
                            搜尋
                        </button>
                    </>
                )}
            </Form>
            {stocks.data.length === 0 ? (
                <div className="card flex flex-col items-start gap-4 p-6">
                    <p className="text-[0.9375rem] text-secondary">
                        {filters.watched && !filters.q
                            ? '還沒有自選股。在股票清單按星號，就會加到這裡。'
                            : '找不到符合的股票，換個代號或名稱試試。'}
                    </p>
                    {filters.watched && !filters.q && (
                        <Link href={marketUrl('/stocks', market)} className={buttonClass({ size: 'sm' })}>
                            去看股票
                        </Link>
                    )}
                </div>
            ) : (
                <div className="card overflow-x-auto">
                    <table className="w-full text-[0.9375rem] whitespace-nowrap tabular-nums">
                        <thead className={table.head}>
                            <tr>
                                <th className={`${table.th} w-0 pr-0!`}>
                                    <span className="sr-only">自選</span>
                                </th>
                                <th className={table.th}>股票</th>
                                <th className={`${table.th} text-right`}>收盤價</th>
                                <th className={`${table.th} hidden text-right sm:table-cell`}>漲跌</th>
                                <th className={`${table.th} text-right`}>漲跌幅</th>
                                <th className={`${table.th} hidden text-right md:table-cell`}>
                                    {volumes[market].column}
                                </th>
                                <th className={`${table.th} hidden md:table-cell`}>日期</th>
                            </tr>
                        </thead>
                        <tbody>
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
        <tr className={`${table.row} relative hover:bg-fill/50`}>
            <td className={`${table.td} pr-0!`}>
                <WatchButton stock={stock} watched={watched} />
            </td>
            <td className={`${table.td} ${table.name}`}>
                {/* The link covers the whole row, so the row is the target. */}
                <Link href={`/stocks/${stock.code}`} className="font-medium after:absolute after:inset-0">
                    {stock.name}
                </Link>{' '}
                <span className="text-secondary max-sm:block max-sm:text-[0.8125rem]">{stock.code}</span>
            </td>
            {price ? (
                <>
                    <td className={`${table.td} text-right font-medium`}>{formatPrice(price.close)}</td>
                    <td className={`${table.td} hidden text-right sm:table-cell`}>
                        <Change value={change} format={formatPrice} />
                    </td>
                    <td className={`${table.td} text-right`}>
                        <Change value={(change / (Number(price.close) - change)) * 100} format={formatPercent} pill />
                    </td>
                    <td className={`${table.td} hidden text-right md:table-cell`}>
                        {volumes[stock.market].format(price.volume)}
                    </td>
                    <td className={`${table.td} hidden text-secondary md:table-cell`}>{price.date}</td>
                </>
            ) : (
                <td colSpan={5} className={`${table.td} text-right text-secondary`}>
                    還沒有成交價
                </td>
            )}
        </tr>
    );
}
