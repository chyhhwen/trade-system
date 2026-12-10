import type { Market } from './types/models';

const whole = new Intl.NumberFormat('zh-TW', { maximumFractionDigits: 0 });
const hundredths = new Intl.NumberFormat('zh-TW', { minimumFractionDigits: 2, maximumFractionDigits: 2 });
const compact = new Intl.NumberFormat('zh-TW', { notation: 'compact', maximumFractionDigits: 1 });

export function formatWhole(value: number) {
    return whole.format(value);
}

export function formatPrice(value: number | string) {
    return hundredths.format(Number(value));
}

/** A price as the order form's field holds it: two decimals and no grouping, such as 2140.00. */
export function fieldPrice(value: number | string) {
    return Number(value).toFixed(2);
}

export function formatPercent(value: number) {
    return `${hundredths.format(value)}%`;
}

export const currencies: Record<Market, string> = { tw: '元', us: '美元' };

/** An amount the server counts in the market's money, whole NT dollars or US cents, in dollars. */
export function inDollars(amount: number, market: Market) {
    return market === 'us' ? amount / 100 : amount;
}

/** An amount of the market's money, such as 1,000,000 for NT dollars or 30,000.00 for US cents. */
export function formatMoney(amount: number, market: Market) {
    return market === 'us' ? hundredths.format(amount / 100) : whole.format(amount);
}

/** How a market counts a day's volume: in board lots of 1,000 shares in Taiwan, and in shares in the US. */
export const volumes: Record<Market, { column: string; unit: string; format: (shares: number) => string }> = {
    tw: { column: '成交張數', unit: '張', format: (shares) => whole.format(Math.floor(shares / 1000)) },
    us: { column: '成交股數', unit: '股', format: (shares) => compact.format(shares) },
};
