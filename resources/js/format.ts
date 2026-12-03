const whole = new Intl.NumberFormat('zh-TW', { maximumFractionDigits: 0 });
const hundredths = new Intl.NumberFormat('zh-TW', { minimumFractionDigits: 2, maximumFractionDigits: 2 });

export function formatWhole(value: number) {
    return whole.format(value);
}

export function formatPrice(value: number | string) {
    return hundredths.format(Number(value));
}

export function formatPercent(value: number) {
    return `${hundredths.format(value)}%`;
}
