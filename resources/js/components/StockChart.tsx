import { router, usePage, usePoll } from '@inertiajs/react';
import { type ReactNode, useEffect, useMemo, useRef, useState } from 'react';

import { formatPrice, formatWhole, volumes } from '../format';
import {
    type Bar,
    type Timeframe,
    barLabel,
    barsFor,
    dayBars,
    minuteBars,
    movingAverage,
    withLiveTrade,
    withQuote,
} from '../kline/bars';
import type { Average } from '../kline/draw';
import { marketMayBeOpen } from '../market';
import type { DailyPrice, Day, Intraday, Market, Quote, Stock } from '../types/models';
import { table } from '../ui';
import Change from './Change';
import { MinusIcon, PlusIcon } from './icons';
import KLineChart, { type KLineHandle } from './KLineChart';
import SegmentedControl from './SegmentedControl';

interface Props {
    stock: Stock;
    /** The imported days, newest first. */
    prices: DailyPrice[];
    /**
     * A year of days from 富果 in live mode, or from Massive for a US stock: missing while it loads, and `null` when
     * it couldn't be fetched.
     */
    history?: Day[] | null;
    /** The minutes of 富果's latest session, once the chart asks for them, or `null` when they couldn't be fetched. */
    intraday?: Intraday | null;
    quote: Quote | null;
    /** The price above the chart. */
    children: ReactNode;
}

const names: Record<Timeframe, string> = { '1m': '1 分', '5m': '5 分', D: '日', W: '週', M: '月' };
const periods = [5, 20, 60];

const isMinutes = (timeframe: Timeframe) => timeframe === '1m' || timeframe === '5m';

/** The fetched days where there are some, and the imported ones they don't cover. */
function combine(prices: DailyPrice[], history: Day[] | null | undefined) {
    if (!history?.length) {
        return prices;
    }

    const fetched = new Set(history.map((day) => day.date));

    return [...history, ...prices.filter((price) => !fetched.has(price.date))];
}

export default function StockChart({ stock, prices, history, intraday, quote, children }: Props) {
    const { usMarket } = usePage().props;
    // Only Taiwanese stocks have live quotes and minute candles.
    const live = usePage().props.live && stock.market === 'tw';
    const fetchesHistory = stock.market === 'us' ? usMarket : live;
    const [selected, setSelected] = useState<Timeframe>('D');
    // The chart keeps the last bars it could draw, dimmed, while the minutes load.
    const [ready, setReady] = useState<Timeframe>('D');
    const [requesting, setRequesting] = useState(false);
    const [mode, setMode] = useState<'chart' | 'table'>('chart');
    const [hidden, setHidden] = useState<number[]>([]);
    const [cursor, setCursor] = useState<number | null>(null);
    const chart = useRef<KLineHandle>(null);

    const loading = isMinutes(selected) && intraday === undefined && requesting;
    const shown = loading ? ready : selected;

    const days = useMemo(() => withQuote(dayBars(combine(prices, history)), quote), [prices, history, quote]);
    const minutes = useMemo(() => {
        if (!intraday) {
            return [];
        }

        const reference = quote?.date === intraday.date && quote.reference_price ? Number(quote.reference_price) : null;

        return withLiveTrade(minuteBars(intraday.date, intraday.candles, reference), quote);
    }, [intraday, quote]);
    const bars = useMemo(() => barsFor(shown, days, minutes), [shown, days, minutes]);
    const averages = useMemo(
        () =>
            periods.map((period) => ({
                period,
                values: movingAverage(bars, period),
                visible: !hidden.includes(period),
            })),
        [bars, hidden],
    );

    // The minutes catch up once a minute while they're on screen, as the quote does every few seconds.
    const { start, stop } = usePoll(60_000, { only: ['intraday'], onBefore: marketMayBeOpen }, { autoStart: false });

    useEffect(() => {
        if (!live || !isMinutes(shown)) {
            return undefined;
        }

        start();

        return stop;
    }, [live, shown, start, stop]);

    function choose(timeframe: Timeframe) {
        setSelected(timeframe);
        setCursor(null);

        if (!isMinutes(timeframe) || intraday !== undefined) {
            setReady(timeframe);
        } else if (!requesting) {
            setRequesting(true);
            router.reload({ only: ['intraday'], onFinish: () => setRequesting(false) });
        }
    }

    const timeframes = (live ? (['1m', '5m', 'D', 'W', 'M'] as const) : (['D', 'W', 'M'] as const)).map((value) => ({
        value,
        label: names[value].replace(' ', ''),
    }));
    const index = cursor !== null && cursor < bars.length ? cursor : bars.length - 1;
    const bar = bars[index];

    return (
        <section aria-label="走勢" className="card flex flex-col gap-5 p-4 sm:p-6">
            {children}
            <div className="flex flex-wrap items-center justify-between gap-2">
                <SegmentedControl
                    label="K 線週期"
                    name="timeframe"
                    size="sm"
                    segments={timeframes}
                    value={selected}
                    onChange={choose}
                />
                <SegmentedControl
                    label="顯示方式"
                    name="view"
                    size="sm"
                    segments={[
                        { value: 'chart', label: 'K 線' },
                        { value: 'table', label: '表格' },
                    ]}
                    value={mode}
                    onChange={setMode}
                />
            </div>

            {bars.length === 0 ? (
                <p className="flex h-40 items-center justify-center rounded-xl bg-surface-2 px-6 text-center text-[0.9375rem] text-secondary">
                    {isMinutes(shown)
                        ? '這段時間還沒有分 K。'
                        : fetchesHistory && history === undefined
                          ? '正在載入 K 線…'
                          : '還沒有成交價，畫不出 K 線。'}
                </p>
            ) : mode === 'table' ? (
                <BarTable bars={bars} timeframe={shown} market={stock.market} />
            ) : (
                <div className="flex flex-col gap-2">
                    {bar && (
                        <Readout bar={bar} timeframe={shown} latest={index === bars.length - 1} market={stock.market} />
                    )}
                    <div className="flex items-center justify-between gap-2">
                        <Legend
                            averages={averages}
                            index={index}
                            onToggle={(period) =>
                                setHidden((hidden) =>
                                    hidden.includes(period) ? hidden.filter((p) => p !== period) : [...hidden, period],
                                )
                            }
                        />
                        <div className="flex shrink-0 gap-1 pointer-coarse:hidden">
                            <ZoomButton label="縮小" onClick={() => chart.current?.zoom(0.8)}>
                                <MinusIcon />
                            </ZoomButton>
                            <ZoomButton label="放大" onClick={() => chart.current?.zoom(1.25)}>
                                <PlusIcon />
                            </ZoomButton>
                        </div>
                    </div>
                    <KLineChart
                        ref={chart}
                        bars={bars}
                        averages={averages}
                        timeframe={shown}
                        market={stock.market}
                        label={`${stock.name}的${names[shown]} K 線，共 ${formatWhole(bars.length)} 根`}
                        dimmed={loading}
                        onCursorChange={setCursor}
                    />
                </div>
            )}

            <p className="text-[0.8125rem] text-secondary" aria-live="polite">
                {loading
                    ? '正在向富果載入分 K…'
                    : stock.market === 'us'
                      ? usSourceOf(usMarket, history, days.length)
                      : sourceOf(live, shown, history, intraday, days.length)}
            </p>
        </section>
    );
}

function sourceOf(
    live: boolean,
    shown: Timeframe,
    history: Day[] | null | undefined,
    intraday: Intraday | null | undefined,
    days: number,
) {
    if (isMinutes(shown)) {
        if (!intraday) {
            return '富果的分 K 暫時拿不到，請稍後再選一次。';
        }

        return `${intraday.date} 的分 K，來自富果行情 API，盤中每分鐘更新。`;
    }

    if (!live) {
        return `日 K 來自每天收盤後匯入的證交所資料，這裡畫出最近 ${formatWhole(days)} 個交易日。`;
    }

    if (history === undefined) {
        return '正在向富果載入一年的日 K…';
    }

    if (history === null) {
        return days === 0
            ? '富果的歷史股價暫時拿不到，稍後重新整理再試。'
            : `富果的歷史股價暫時拿不到，先畫匯入的 ${formatWhole(days)} 個交易日。`;
    }

    return '日 K 來自富果行情 API，盤中跟著即時報價更新。';
}

function usSourceOf(usMarket: boolean, history: Day[] | null | undefined, days: number) {
    if (!usMarket) {
        return `日 K 來自之前匯入的 Massive 資料，這裡畫出最近 ${formatWhole(days)} 個交易日。`;
    }

    if (history === undefined) {
        return '正在向 Massive 載入一年的日 K…';
    }

    if (history === null) {
        return days === 0
            ? 'Massive 免費方案每分鐘只能查 5 次，歷史股價暫時拿不到，稍後重新整理再試。'
            : `Massive 免費方案每分鐘只能查 5 次，歷史股價暫時拿不到，先畫匯入的 ${formatWhole(days)} 個交易日，稍後重新整理再試。`;
    }

    return '日 K 來自 Massive，每天美股收盤後更新，分割前的價格已經換算成分割後的。';
}

interface ReadoutProps {
    bar: Bar;
    timeframe: Timeframe;
    latest: boolean;
    market: Market;
}

/** The bar under the crosshair, or the newest one, in words. */
function Readout({ bar, timeframe, latest, market }: ReadoutProps) {
    const change = bar.previousClose === null ? null : bar.close - bar.previousClose;
    const prices = [
        ['開', bar.open],
        ['高', bar.high],
        ['低', bar.low],
        ['收', bar.close],
    ] as const;

    return (
        <div className="flex min-h-[3.9rem] flex-wrap content-start items-baseline gap-x-3.5 gap-y-0.5 text-[0.8125rem] tabular-nums sm:min-h-0">
            <p className="font-semibold">
                {barLabel(bar, timeframe)}
                {latest && <span className="ml-1.5 font-normal text-secondary">最新</span>}
            </p>
            <dl className="contents">
                {prices.map(([name, price]) => (
                    <div key={name} className="flex gap-1">
                        <dt className="text-secondary">{name}</dt>
                        <dd>{formatPrice(price)}</dd>
                    </div>
                ))}
                {change !== null && bar.previousClose !== null && (
                    <div className="flex gap-1">
                        <dt className="text-secondary">漲跌</dt>
                        <dd>
                            <Change value={change} format={formatPrice} percent={(change / bar.previousClose) * 100} />
                        </dd>
                    </div>
                )}
                <div className="flex gap-1">
                    <dt className="text-secondary">量</dt>
                    <dd>
                        {volumes[market].format(bar.volume)} {volumes[market].unit}
                    </dd>
                </div>
            </dl>
        </div>
    );
}

interface LegendProps {
    averages: Average[];
    index: number;
    onToggle: (period: number) => void;
}

/** Names each moving average beside its line's color, with its value at the crosshair. A press hides or shows it. */
function Legend({ averages, index, onToggle }: LegendProps) {
    return (
        // On a phone each average gets a column, with its value under its name, so values never rewrap.
        <div className="-ml-2 grid flex-1 grid-cols-3 sm:flex sm:flex-wrap sm:items-center sm:gap-x-0.5">
            {averages.map(({ period, values, visible }) => {
                const value = values[index];

                return (
                    <button
                        key={period}
                        type="button"
                        aria-pressed={visible}
                        title={visible ? `隱藏 ${period} 均線` : `顯示 ${period} 均線`}
                        onClick={() => onToggle(period)}
                        className="pressable flex cursor-pointer flex-col items-start rounded-xl px-2 py-1 text-[0.8125rem] tabular-nums hover:bg-fill aria-[pressed=false]:opacity-45 sm:h-8 sm:flex-row sm:items-center sm:gap-1.5 sm:rounded-full sm:py-0"
                    >
                        <span className="flex items-center gap-1.5">
                            <span
                                aria-hidden
                                className="h-0.5 w-3.5 rounded-full"
                                style={{ backgroundColor: `var(--chart-ma-${period})` }}
                            />
                            <span className="text-secondary">MA{period}</span>
                        </span>
                        <span>{value === null || value === undefined ? '–' : formatPrice(value)}</span>
                    </button>
                );
            })}
        </div>
    );
}

function ZoomButton({ label, onClick, children }: { label: string; onClick: () => void; children: ReactNode }) {
    return (
        <button
            type="button"
            aria-label={label}
            title={label}
            onClick={onClick}
            className="pressable inline-flex size-8 cursor-pointer items-center justify-center rounded-full bg-fill text-base hover:bg-fill-strong"
        >
            {children}
        </button>
    );
}

/** The chart's bars as a table, newest first: the same numbers for anyone who'd rather read them. */
function BarTable({ bars, timeframe, market }: { bars: Bar[]; timeframe: Timeframe; market: Market }) {
    return (
        <div className="max-h-[26rem] overflow-auto rounded-xl border border-separator">
            <table className="w-full text-[0.875rem] whitespace-nowrap tabular-nums">
                <thead className={`${table.head} sticky top-0 z-10 bg-surface`}>
                    <tr>
                        <th className={table.th}>{isMinutes(timeframe) ? '時間' : '日期'}</th>
                        <th className={`${table.th} text-right`}>開盤</th>
                        <th className={`${table.th} text-right`}>最高</th>
                        <th className={`${table.th} text-right`}>最低</th>
                        <th className={`${table.th} text-right`}>收盤</th>
                        <th className={`${table.th} text-right`}>漲跌</th>
                        <th className={`${table.th} text-right`}>{volumes[market].column}</th>
                    </tr>
                </thead>
                <tbody>
                    {bars.toReversed().map((bar) => (
                        <tr key={`${bar.date} ${bar.time}`} className={table.row}>
                            <td className={table.td}>{barLabel(bar, timeframe)}</td>
                            <td className={`${table.td} text-right`}>{formatPrice(bar.open)}</td>
                            <td className={`${table.td} text-right`}>{formatPrice(bar.high)}</td>
                            <td className={`${table.td} text-right`}>{formatPrice(bar.low)}</td>
                            <td className={`${table.td} text-right font-medium`}>{formatPrice(bar.close)}</td>
                            <td className={`${table.td} text-right`}>
                                {bar.previousClose === null ? (
                                    '–'
                                ) : (
                                    <Change value={bar.close - bar.previousClose} format={formatPrice} />
                                )}
                            </td>
                            <td className={`${table.td} text-right`}>{volumes[market].format(bar.volume)}</td>
                        </tr>
                    ))}
                </tbody>
            </table>
        </div>
    );
}
