import type { Candle, Quote } from '../types/models';

/** One candle on the chart, with prices as numbers. */
export interface Bar {
    /** The session's date, such as `2026-12-07`, or the first session's for a week or month. */
    date: string;
    /** When a minute bar starts in Taipei, such as `09:05`. */
    time: string | null;
    open: number;
    high: number;
    low: number;
    close: number;
    /** Shares. */
    volume: number;
    /** The close before this bar, for its change, when it's known. */
    previousClose: number | null;
}

export type Timeframe = '1m' | '5m' | 'D' | 'W' | 'M';

/** Days as the server sends them: newest or oldest first, with decimals as strings. */
interface DayLike {
    date: string;
    open: string;
    high: string;
    low: string;
    close: string;
    change: string | null;
    volume: number;
}

export function dayBars(days: DayLike[]): Bar[] {
    const sorted = [...days].sort((a, b) => a.date.localeCompare(b.date));

    return sorted.map((day, index) => {
        const close = Number(day.close);
        const previous = sorted[index - 1];

        return {
            date: day.date,
            time: null,
            open: Number(day.open),
            high: Number(day.high),
            low: Number(day.low),
            close,
            volume: day.volume,
            previousClose: previous ? Number(previous.close) : day.change === null ? null : close - Number(day.change),
        };
    });
}

/** Adds the session in progress, or brings it up to date, from the live quote. */
export function withQuote(bars: Bar[], quote: Quote | null): Bar[] {
    if (!quote?.open_price || !quote.high_price || !quote.low_price || !quote.last_price) {
        return bars;
    }

    const last = bars.at(-1);

    if (last && last.date > quote.date) {
        return bars;
    }

    const today: Bar = {
        date: quote.date,
        time: null,
        open: Number(quote.open_price),
        high: Number(quote.high_price),
        low: Number(quote.low_price),
        close: Number(quote.last_price),
        volume: quote.total?.trade_volume ?? 0,
        previousClose: quote.reference_price ? Number(quote.reference_price) : (last?.close ?? null),
    };

    return last?.date === quote.date ? [...bars.slice(0, -1), today] : [...bars, today];
}

const taipeiClock = new Intl.DateTimeFormat('en-GB', {
    timeZone: 'Asia/Taipei',
    hour: '2-digit',
    minute: '2-digit',
    hourCycle: 'h23',
});

export function minuteBars(date: string, candles: Candle[], referencePrice: number | null): Bar[] {
    return candles.map((candle, index) => ({
        date,
        time: taipeiClock.format(new Date(candle.date)),
        open: Number(candle.open),
        high: Number(candle.high),
        low: Number(candle.low),
        close: Number(candle.close),
        volume: candle.volume,
        previousClose: index > 0 ? Number(candles[index - 1].close) : referencePrice,
    }));
}

/**
 * Brings the session's minutes up to the live quote between fetches of the candles. The shares traded since the
 * candles were fetched are the quote's total less theirs.
 */
export function withLiveTrade(minutes: Bar[], quote: Quote | null): Bar[] {
    const last = minutes.at(-1);

    if (!last?.time || !quote?.last_price || !quote.last_updated || quote.date !== last.date) {
        return minutes;
    }

    const time = taipeiClock.format(new Date(quote.last_updated));
    const price = Number(quote.last_price);
    const counted = minutes.reduce((sum, bar) => sum + bar.volume, 0);
    const since = Math.max((quote.total?.trade_volume ?? counted) - counted, 0);

    if (time === last.time) {
        const current = {
            ...last,
            high: Math.max(last.high, price),
            low: Math.min(last.low, price),
            close: price,
            volume: last.volume + since,
        };

        return [...minutes.slice(0, -1), current];
    }

    if (time < last.time || since === 0) {
        return minutes;
    }

    const next = { date: last.date, time, open: price, high: price, low: price, close: price, volume: since };

    return [...minutes, { ...next, previousClose: last.close }];
}

/** The Monday of `date`'s week. */
function weekOf(date: string) {
    const day = new Date(`${date}T00:00:00Z`);
    day.setUTCDate(day.getUTCDate() - ((day.getUTCDay() + 6) % 7));

    return day.toISOString().slice(0, 10);
}

/** The start of the five minutes that `time` falls in, such as `09:05` for `09:07`. */
function fiveMinutesOf(time: string | null) {
    const [hour, minute] = (time ?? '00:00').split(':');

    return `${hour}:${String(Math.floor(Number(minute) / 5) * 5).padStart(2, '0')}`;
}

/** Joins neighboring bars that fall in the same period into one. */
function merge(bars: Bar[], period: (bar: Bar) => string): Bar[] {
    const merged: Bar[] = [];
    let current: string | undefined;

    for (const bar of bars) {
        const key = period(bar);
        const last = merged.at(-1);

        if (last && key === current) {
            last.high = Math.max(last.high, bar.high);
            last.low = Math.min(last.low, bar.low);
            last.close = bar.close;
            last.volume += bar.volume;
        } else {
            merged.push({ ...bar, previousClose: last?.close ?? bar.previousClose });
            current = key;
        }
    }

    return merged;
}

/** The bars for `timeframe`, from the days and the session's minutes. */
export function barsFor(timeframe: Timeframe, days: Bar[], minutes: Bar[]): Bar[] {
    switch (timeframe) {
        case '1m':
            return minutes;
        case '5m':
            return merge(minutes, (bar) => fiveMinutesOf(bar.time));
        case 'D':
            return days;
        case 'W':
            return merge(days, (bar) => weekOf(bar.date));
        case 'M':
            return merge(days, (bar) => bar.date.slice(0, 7));
    }
}

/** The average close of the `period` bars up to each bar, or `null` until there are that many. */
export function movingAverage(bars: Bar[], period: number): (number | null)[] {
    let sum = 0;

    return bars.map((bar, index) => {
        sum += bar.close;

        if (index >= period) {
            sum -= bars[index - period].close;
        }

        return index >= period - 1 ? sum / period : null;
    });
}

/** How a bar is named in the readout and the table. */
export function barLabel(bar: Bar, timeframe: Timeframe) {
    switch (timeframe) {
        case '1m':
        case '5m':
            return bar.time ?? bar.date;
        case 'D':
            return bar.date;
        case 'W':
            return `${bar.date} 當週`;
        case 'M':
            return `${bar.date.slice(0, 4)} 年 ${Number(bar.date.slice(5, 7))} 月`;
    }
}
