import { usePage, usePoll } from '@inertiajs/react';
import { useState } from 'react';

import Change from '../../components/Change';
import LiveQuote from '../../components/LiveQuote';
import OrderForm from '../../components/OrderForm';
import StockChart from '../../components/StockChart';
import WatchButton from '../../components/WatchButton';
import { fieldPrice, formatPrice, volumes } from '../../format';
import AppLayout from '../../layouts/AppLayout';
import { marketMayBeOpen } from '../../market';
import type { DailyPrice, Day, Intraday, Market, Quote, Stock } from '../../types/models';

interface Props {
    stock: Stock;
    /** The imported days, newest first. */
    prices: DailyPrice[];
    watched: boolean;
    cash: number;
    sellable: number;
    quote: Quote | null;
    history?: Day[] | null;
    intraday?: Intraday | null;
}

const clock = new Intl.DateTimeFormat('zh-TW', {
    timeZone: 'Asia/Taipei',
    hour: '2-digit',
    minute: '2-digit',
    second: '2-digit',
    hourCycle: 'h23',
});

const kinds = {
    tw: { common: '上市股票', etf: 'ETF' },
    us: { common: '美股', etf: '美股 ETF' },
};

export default function Show({ stock, prices, watched, cash, sellable, quote, history, intraday }: Props) {
    const { live } = usePage().props;
    const current = quote?.last_price ?? prices[0]?.close;
    const [price, setPrice] = useState(current ? fieldPrice(current) : '');

    usePoll(5000, { only: ['quote'], onBefore: marketMayBeOpen }, { autoStart: live && stock.market === 'tw' });

    return (
        <AppLayout
            back={{ href: stock.market === 'us' ? '/stocks?market=us' : '/stocks', label: '股票' }}
            title={stock.name}
            accessory={<WatchButton stock={stock} watched={watched} />}
            subtitle={`${stock.code}・${kinds[stock.market][stock.kind]}`}
            market={stock.market}
        >
            <div className="grid items-start gap-6 lg:grid-cols-[minmax(0,1fr)_22rem]">
                <div className="flex min-w-0 flex-col gap-6">
                    <StockChart stock={stock} prices={prices} history={history} intraday={intraday} quote={quote}>
                        <PriceSummary quote={quote} latest={prices[0]} market={stock.market} />
                    </StockChart>
                    {quote && <LiveQuote quote={quote} onPickPrice={(picked) => setPrice(fieldPrice(picked))} />}
                </div>
                <div className="lg:sticky lg:top-20">
                    <OrderForm stock={stock} price={price} onPriceChange={setPrice} cash={cash} sellable={sellable} />
                </div>
            </div>
        </AppLayout>
    );
}

/** The price now: the live trade, or else the last close. */
function PriceSummary({ quote, latest, market }: { quote: Quote | null; latest?: DailyPrice; market: Market }) {
    const volume = volumes[market];

    if (quote) {
        const traded = quote.last_price !== null;
        const price = quote.last_price ?? quote.reference_price;
        const tradedVolume = `${volume.format(quote.total?.trade_volume ?? 0)} ${volume.unit}`;
        const when = quote.is_close
            ? `${quote.date} 收盤`
            : quote.last_updated
              ? `即時・${clock.format(new Date(quote.last_updated))}`
              : quote.date;

        return (
            <Summary
                price={price}
                change={traded ? Number(quote.change ?? 0) : 0}
                percent={traded ? Number(quote.change_percent ?? 0) : 0}
                note={traded ? `${when}・成交 ${tradedVolume}` : '今天還沒成交，這是參考價'}
            />
        );
    }

    if (!latest) {
        return <Summary price={null} change={0} percent={0} note="還沒有成交價" />;
    }

    const change = Number(latest.change);

    return (
        <Summary
            price={latest.close}
            change={change}
            percent={(change / (Number(latest.close) - change)) * 100}
            note={`${latest.date} ${market === 'us' ? '美東時間收盤' : '收盤'}・成交 ${volume.format(latest.volume)} ${volume.unit}`}
        />
    );
}

interface SummaryProps {
    price: string | null;
    change: number;
    percent: number;
    note: string;
}

function Summary({ price, change, percent, note }: SummaryProps) {
    return (
        <div className="flex flex-col gap-1.5">
            <p className="flex flex-wrap items-baseline gap-x-3 gap-y-1">
                <span className="text-[2.5rem] leading-none font-bold tracking-[-0.02em] sm:text-5xl">
                    {price ? formatPrice(price) : '–'}
                </span>
                {price && (
                    <span className="text-lg font-semibold">
                        <Change value={change} format={formatPrice} percent={percent} />
                    </span>
                )}
            </p>
            <p className="text-[0.8125rem] text-secondary tabular-nums">{note}</p>
        </div>
    );
}
