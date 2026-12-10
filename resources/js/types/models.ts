// Rust sends decimals as strings so that they keep their precision.

export interface DailyPrice {
    id: number;
    date: string;
    open: string;
    high: string;
    low: string;
    close: string;
    change: string;
    volume: number;
}

/** A day from 富果's history in live mode, or Massive's for a US stock, shaped like a `DailyPrice`. */
export interface Day {
    date: string;
    open: string;
    high: string;
    low: string;
    close: string;
    change: string | null;
    volume: number;
}

/** A minute's trades in live mode. `date` is when the minute starts, and `volume` is in shares. */
export interface Candle {
    date: string;
    open: string;
    high: string;
    low: string;
    close: string;
    volume: number;
}

/** A session's minute candles. */
export interface Intraday {
    date: string;
    candles: Candle[];
}

export type StockKind = 'common' | 'etf';

/** Where a stock trades. Money for a Taiwanese stock counts whole NT dollars, and for a US one cents. */
export type Market = 'tw' | 'us';

export interface Stock {
    id: number;
    code: string;
    name: string;
    kind: StockKind;
    market: Market;
}

/** A price in the order book and the shares waiting at it. */
export interface Level {
    price: string;
    size: number;
}

/** A stock's latest session so far. Its prices are missing until it trades. */
export interface Quote {
    date: string;
    reference_price: string | null;
    open_price: string | null;
    high_price: string | null;
    low_price: string | null;
    last_price: string | null;
    change: string | null;
    change_percent: string | null;
    bids: Level[];
    asks: Level[];
    /** Shares traded so far. */
    total: { trade_volume: number } | null;
    is_close: boolean;
    last_updated: string | null;
}

export interface QuotedStock extends Stock {
    latest_price: DailyPrice | null;
}

export type Side = 'buy' | 'sell';

export interface Order {
    id: number;
    side: Side;
    price: string;
    quantity: number;
    trade_date: string;
    /** The day whose prices filled or expired the order, which is later than `trade_date` after a holiday. */
    settled_on: string | null;
    status: 'pending' | 'filled' | 'expired' | 'cancelled';
    filled_price: string | null;
    amount: number;
    fee: number;
    tax: number;
    stock: Stock;
}

export interface OrderPreview {
    stock_id: number;
    side: Side;
    price: string;
    quantity: number;
    amount: number;
    fee: number;
    tax: number;
    trade_date: string;
}

export interface Paginated<T> {
    data: T[];
    current_page: number;
    last_page: number;
    total: number;
    prev_page_url: string | null;
    next_page_url: string | null;
}
