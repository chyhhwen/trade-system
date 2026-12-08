const whole = new Intl.NumberFormat('zh-TW', { maximumFractionDigits: 0 });
const hundredths = new Intl.NumberFormat('zh-TW', { minimumFractionDigits: 2, maximumFractionDigits: 2 });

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
