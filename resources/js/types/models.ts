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

export interface Stock {
    id: number;
    code: string;
    name: string;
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
