import { formatPrice, volumes } from '../format';
import type { Market } from '../types/models';
import type { Bar, Timeframe } from './bars';

export interface Theme {
    up: string;
    down: string;
    flat: string;
    /** Behind white text, where the marks' own colors would be too light. */
    upFill: string;
    downFill: string;
    grid: string;
    crosshair: string;
    /** Axis text. */
    text: string;
    /** Strong text, and the crosshair's labels. */
    label: string;
    surface: string;
    font: string;
    /** Each moving average's color, by its period. */
    averages: Record<number, string>;
}

export interface Average {
    period: number;
    values: (number | null)[];
    visible: boolean;
}

export interface View {
    /** The room each bar takes, in CSS pixels. */
    slot: number;
    /** How many bars the newest one sits right of its resting place. Past 0 or the oldest bar, an edge is resisting. */
    offset: number;
}

export interface Range {
    low: number;
    high: number;
}

/** The top of the volume scale, in the market's units. */
export function volumeLabel(shares: number, market: Market) {
    return `${volumes[market].format(shares)} ${volumes[market].unit}`;
}

export interface Scene {
    width: number;
    height: number;
    bars: Bar[];
    averages: Average[];
    view: View;
    prices: Range;
    volumeMax: number;
    market: Market;
    cursor: { index: number; y: number | null } | null;
    timeframe: Timeframe;
    theme: Theme;
}

export interface Layout {
    plotLeft: number;
    plotRight: number;
    priceTop: number;
    priceBottom: number;
    volumeTop: number;
    volumeBottom: number;
    height: number;
}

/** Space between the newest bar and the price axis. */
const GUTTER = 8;
const AXIS_BAND = 24;

export function layoutFor(width: number, height: number, axisWidth: number): Layout {
    const volumeHeight = Math.max(36, Math.round(height * 0.17));
    const volumeBottom = height - AXIS_BAND;

    return {
        plotLeft: 0,
        plotRight: width - axisWidth,
        priceTop: 16,
        priceBottom: volumeBottom - volumeHeight - 14,
        volumeTop: volumeBottom - volumeHeight,
        volumeBottom,
        height,
    };
}

/** Where bar `index` is centered. */
export function barX(index: number, count: number, view: View, layout: Layout) {
    return layout.plotRight - GUTTER - view.slot / 2 - (count - 1 - index - view.offset) * view.slot;
}

/** Where `x` falls between the bars' centers, as a fractional index. */
export function positionAt(x: number, count: number, view: View, layout: Layout) {
    return count - 1 - view.offset - (layout.plotRight - GUTTER - view.slot / 2 - x) / view.slot;
}

/** The bar nearest to `x`, which may be outside the bars when `x` is past them. */
export function indexAt(x: number, count: number, view: View, layout: Layout) {
    return Math.round(positionAt(x, count, view, layout));
}

/** The offset that puts `position`, a fractional index, at `x`. */
export function offsetPlacing(position: number, x: number, count: number, slot: number, layout: Layout) {
    return count - 1 - position - (layout.plotRight - GUTTER - slot / 2 - x) / slot;
}

/** How far the chart scrolls back before the oldest bar reaches the left edge. */
export function maxOffset(count: number, view: Pick<View, 'slot'>, layout: Layout) {
    return Math.max(0, count - (layout.plotRight - layout.plotLeft - GUTTER) / view.slot);
}

export function visibleRange(count: number, view: View, layout: Layout): [number, number] {
    const first = Math.max(0, indexAt(layout.plotLeft, count, view, layout) - 1);
    const last = Math.min(count - 1, indexAt(layout.plotRight, count, view, layout) + 1);

    return [first, last];
}

/** The prices and volumes the visible bars and averages span, with a little room above and below the prices. */
export function extentOf(bars: Bar[], averages: Average[], [first, last]: [number, number]) {
    let low = Infinity;
    let high = -Infinity;
    let volume = 0;

    for (let index = first; index <= last; index++) {
        const bar = bars[index];
        low = Math.min(low, bar.low);
        high = Math.max(high, bar.high);
        volume = Math.max(volume, bar.volume);

        for (const average of averages) {
            const value = average.visible ? average.values[index] : null;

            if (value !== null && value !== undefined) {
                low = Math.min(low, value);
                high = Math.max(high, value);
            }
        }
    }

    if (!Number.isFinite(low)) {
        return null;
    }

    // A flat stretch still gets some height, so its candles sit in the middle.
    const padding = Math.max((high - low) * 0.08, high * 0.004, 0.01);

    return { prices: { low: low - padding, high: high + padding }, volume: Math.max(volume, 1) };
}

export function direction(bar: Bar): 'up' | 'down' | 'flat' {
    if (bar.close !== bar.open) {
        return bar.close > bar.open ? 'up' : 'down';
    }

    if (bar.previousClose === null || bar.close === bar.previousClose) {
        return 'flat';
    }

    return bar.close > bar.previousClose ? 'up' : 'down';
}

function niceStep(range: number, count: number) {
    const raw = range / Math.max(count, 1);
    const power = 10 ** Math.floor(Math.log10(raw));
    const fraction = raw / power;
    const nice = fraction <= 1 ? 1 : fraction <= 2 ? 2 : fraction <= 2.5 ? 2.5 : fraction <= 5 ? 5 : 10;

    return nice * power;
}

/** Labels for the time axis at the start of each month, year or hour, depending on the bars. */
function timeMark(bar: Bar, previous: Bar | undefined, timeframe: Timeframe): string | null {
    if (!previous) {
        return null;
    }

    if (timeframe === '1m' || timeframe === '5m') {
        const hour = bar.time?.slice(0, 2);

        return hour !== previous.time?.slice(0, 2) ? `${hour}:00` : null;
    }

    const month = bar.date.slice(0, 7);

    if (month === previous.date.slice(0, 7)) {
        return null;
    }

    const [year, number] = month.split('-');

    if (number === '01' || year !== previous.date.slice(0, 4)) {
        return year;
    }

    if (timeframe === 'M' && !['04', '07', '10'].includes(number)) {
        return null;
    }

    return `${Number(number)}月`;
}

/** The name of a bar in the crosshair's label on the time axis. */
export function axisLabel(bar: Bar, timeframe: Timeframe) {
    switch (timeframe) {
        case '1m':
        case '5m':
            return bar.time ?? '';
        case 'M':
            return bar.date.slice(0, 7).replace('-', '/');
        default:
            return bar.date.replaceAll('-', '/');
    }
}

const crisp = (value: number) => Math.round(value) + 0.5;

function pill(
    ctx: CanvasRenderingContext2D,
    text: string,
    x: number,
    y: number,
    { fill, ink, align = 'left' }: { fill: string; ink: string; align?: 'left' | 'center' },
) {
    const width = ctx.measureText(text).width + 10;
    const left = align === 'center' ? x - width / 2 : x;

    ctx.fillStyle = fill;
    ctx.beginPath();
    ctx.roundRect(left, y - 9, width, 18, 5);
    ctx.fill();
    ctx.fillStyle = ink;
    ctx.textAlign = 'left';
    ctx.fillText(text, left + 5, y + 0.5);
}

export function draw(ctx: CanvasRenderingContext2D, scene: Scene, layout: Layout) {
    const { bars, view, prices, theme, timeframe } = scene;
    const count = bars.length;

    ctx.clearRect(0, 0, scene.width, scene.height);
    ctx.font = `500 11px ${theme.font}`;
    ctx.textBaseline = 'middle';

    if (count === 0) {
        return;
    }

    const span = prices.high - prices.low || 1;
    const priceY = (price: number) =>
        layout.priceBottom - ((price - prices.low) / span) * (layout.priceBottom - layout.priceTop);
    const volumeY = (volume: number) =>
        layout.volumeBottom - (volume / scene.volumeMax) * (layout.volumeBottom - layout.volumeTop);
    const [first, last] = visibleRange(count, view, layout);
    const colorOf = (bar: Bar) => theme[direction(bar)];

    // Price grid, with the axis on the right.
    const step = niceStep(span, Math.max(2, Math.floor((layout.priceBottom - layout.priceTop) / 56)));
    const decimals = step >= 1 ? 0 : step >= 0.1 ? 1 : 2;
    const tickFormat = new Intl.NumberFormat('zh-TW', {
        minimumFractionDigits: decimals,
        maximumFractionDigits: decimals,
    });

    ctx.lineWidth = 1;
    ctx.strokeStyle = theme.grid;
    ctx.fillStyle = theme.text;
    ctx.textAlign = 'left';

    for (let tick = Math.ceil(prices.low / step) * step; tick <= prices.high; tick += step) {
        const y = priceY(tick);

        if (y < layout.priceTop - 4 || y > layout.priceBottom + 4) {
            continue;
        }

        ctx.beginPath();
        ctx.moveTo(layout.plotLeft, crisp(y));
        ctx.lineTo(layout.plotRight, crisp(y));
        ctx.stroke();
        ctx.fillText(tickFormat.format(tick), layout.plotRight + 8, y);
    }

    // The volume panel's baseline and its scale.
    ctx.beginPath();
    ctx.moveTo(layout.plotLeft, crisp(layout.volumeBottom));
    ctx.lineTo(layout.plotRight, crisp(layout.volumeBottom));
    ctx.stroke();
    ctx.fillText(volumeLabel(scene.volumeMax, scene.market), layout.plotRight + 8, layout.volumeTop + 6);

    ctx.save();
    ctx.beginPath();
    ctx.rect(layout.plotLeft, 0, layout.plotRight - layout.plotLeft, layout.height);
    ctx.clip();

    // Time marks: a gridline and a label where a month, year or hour begins.
    ctx.textAlign = 'center';
    let lastLabelX = -Infinity;

    for (let index = Math.max(1, first); index <= last; index++) {
        const mark = timeMark(bars[index], bars[index - 1], timeframe);
        const x = barX(index, count, view, layout) - view.slot / 2;

        if (!mark || x - lastLabelX < 56) {
            continue;
        }

        lastLabelX = x;
        ctx.strokeStyle = theme.grid;
        ctx.beginPath();
        ctx.moveTo(crisp(x), layout.priceTop);
        ctx.lineTo(crisp(x), layout.volumeBottom);
        ctx.stroke();

        // A label cut off at either edge would misread, so it waits until it's whole.
        const half = ctx.measureText(mark).width / 2;

        if (x - half >= layout.plotLeft && x + half <= layout.plotRight) {
            ctx.fillStyle = theme.text;
            ctx.fillText(mark, x, layout.volumeBottom + AXIS_BAND / 2 + 1);
        }
    }

    const body = Math.max(1, Math.min(24, Math.floor(view.slot * 0.68)));
    const radius = Math.min(1.5, body / 4);

    for (let index = first; index <= last; index++) {
        const bar = bars[index];
        const x = barX(index, count, view, layout);
        const left = Math.round(x - body / 2);
        const color = colorOf(bar);

        // Volume, kept quieter than the candles above it.
        ctx.globalAlpha = 0.45;
        ctx.fillStyle = color;
        const top = volumeY(bar.volume);
        ctx.fillRect(left, top, body, layout.volumeBottom - top);
        ctx.globalAlpha = 1;

        // The wick spans the bar's range, and the body runs from the open to the close.
        const center = body >= 3 ? left + Math.floor(body / 2) + 0.5 : crisp(x);
        ctx.strokeStyle = color;
        ctx.beginPath();
        ctx.moveTo(center, priceY(bar.high));
        ctx.lineTo(center, priceY(bar.low));
        ctx.stroke();

        if (body >= 3) {
            const openY = priceY(bar.open);
            const closeY = priceY(bar.close);
            const height = Math.max(1, Math.abs(closeY - openY));
            ctx.fillStyle = color;
            ctx.beginPath();
            ctx.roundRect(left, Math.min(openY, closeY), body, height, height > 2 * radius ? radius : 0);
            ctx.fill();
        }
    }

    // Moving averages, broken where there aren't yet enough bars.
    ctx.lineWidth = 1.5;
    ctx.lineJoin = 'round';
    ctx.lineCap = 'round';

    for (const average of scene.averages) {
        if (!average.visible) {
            continue;
        }

        ctx.strokeStyle = theme.averages[average.period] ?? theme.text;
        ctx.beginPath();
        let drawing = false;

        for (let index = first; index <= last; index++) {
            const value = average.values[index];

            if (value === null) {
                drawing = false;
                continue;
            }

            const x = barX(index, count, view, layout);
            const y = priceY(value);
            if (drawing) {
                ctx.lineTo(x, y);
            } else {
                ctx.moveTo(x, y);
            }
            drawing = true;
        }

        ctx.stroke();
    }

    ctx.lineWidth = 1;

    // Label only the extremes in view, so most values stay in the readout and the table.
    let highest = first;
    let lowest = first;

    for (let index = first; index <= last; index++) {
        if (bars[index].high > bars[highest].high) highest = index;
        if (bars[index].low < bars[lowest].low) lowest = index;
    }

    if (last - first >= 2) {
        ctx.fillStyle = theme.text;
        ctx.strokeStyle = theme.text;

        for (const [index, price, below] of [
            [highest, bars[highest].high, false],
            [lowest, bars[lowest].low, true],
        ] as const) {
            const x = barX(index, count, view, layout);
            const y = priceY(price) + (below ? 7 : -7);
            const text = formatPrice(price);
            const leftward = x + ctx.measureText(text).width + 18 > layout.plotRight;

            ctx.textAlign = leftward ? 'right' : 'left';
            ctx.beginPath();
            ctx.moveTo(x, y);
            ctx.lineTo(x + (leftward ? -8 : 8), y);
            ctx.stroke();
            ctx.fillText(text, x + (leftward ? -11 : 11), y);
        }
    }

    ctx.restore();

    // The newest close, as a line across the chart and a label on the axis.
    const newest = bars[count - 1];
    const closeY = priceY(newest.close);

    if (closeY >= layout.priceTop && closeY <= layout.priceBottom) {
        const side = direction(newest);
        ctx.strokeStyle = colorOf(newest);
        ctx.globalAlpha = 0.7;
        ctx.setLineDash([3, 3]);
        ctx.beginPath();
        ctx.moveTo(layout.plotLeft, crisp(closeY));
        ctx.lineTo(layout.plotRight, crisp(closeY));
        ctx.stroke();
        ctx.setLineDash([]);
        ctx.globalAlpha = 1;
        pill(ctx, formatPrice(newest.close), layout.plotRight + 2, closeY, {
            fill: side === 'up' ? theme.upFill : side === 'down' ? theme.downFill : theme.label,
            ink: side === 'flat' ? theme.surface : '#ffffff',
        });
    }

    // The crosshair finds the bar; its labels sit on the axes.
    const cursor = scene.cursor;
    const hovered = cursor ? bars[cursor.index] : undefined;

    if (cursor && hovered) {
        const x = crisp(barX(cursor.index, count, view, layout));
        ctx.strokeStyle = theme.crosshair;
        ctx.beginPath();
        ctx.moveTo(x, layout.priceTop - 8);
        ctx.lineTo(x, layout.volumeBottom);

        if (cursor.y !== null && cursor.y >= layout.priceTop && cursor.y <= layout.priceBottom) {
            ctx.moveTo(layout.plotLeft, crisp(cursor.y));
            ctx.lineTo(layout.plotRight, crisp(cursor.y));
        }

        ctx.stroke();

        if (cursor.y !== null && cursor.y >= layout.priceTop && cursor.y <= layout.priceBottom) {
            const price =
                prices.low + ((layout.priceBottom - cursor.y) / (layout.priceBottom - layout.priceTop)) * span;
            pill(ctx, formatPrice(price), layout.plotRight + 2, cursor.y, { fill: theme.label, ink: theme.surface });
        }

        const label = axisLabel(hovered, timeframe);
        const half = ctx.measureText(label).width / 2 + 5;
        const labelX = Math.min(Math.max(x, layout.plotLeft + half), layout.plotRight - half);
        pill(ctx, label, labelX, layout.volumeBottom + AXIS_BAND / 2 + 1, {
            fill: theme.label,
            ink: theme.surface,
            align: 'center',
        });
    }
}
