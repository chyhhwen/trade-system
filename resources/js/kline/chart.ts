import { formatPrice } from '../format';
import type { Market } from '../types/models';
import type { Bar, Timeframe } from './bars';
import {
    type Average,
    type Layout,
    type Theme,
    barX,
    draw,
    extentOf,
    indexAt,
    layoutFor,
    maxOffset,
    offsetPlacing,
    positionAt,
    visibleRange,
    volumeLabel,
} from './draw';
import { Decay, Spring, prefersReducedMotion, rubberband, unrubberband } from './motion';

export interface ChartData {
    bars: Bar[];
    averages: Average[];
    timeframe: Timeframe;
    market: Market;
}

interface Listeners {
    /** The bar under the crosshair changed, or the crosshair went away. */
    cursor: (index: number | null) => void;
    /** The newest bar scrolled out of view, or back in. */
    away: (away: boolean) => void;
}

interface Point {
    x: number;
    y: number;
}

interface Drag {
    pointer: number;
    startX: number;
    /** The offset where the drag started, before the edges' resistance. */
    startOffset: number;
    moved: boolean;
    samples: { time: number; offset: number }[];
}

type Motion = { decay: Decay } | { spring: Spring };

const MIN_SLOT = 2;
const MAX_SLOT = 40;

/** How many bars each timeframe fits across the chart until the user zooms. */
const fitting: Record<Timeframe, number> = { '1m': 120, '5m': 54, D: 90, W: 60, M: 48 };

/** How far a press moves before it's a drag, and how long a finger rests before it scrubs instead. */
const SLOP = { mouse: 3, touch: 8 };
const LONG_PRESS = 350;

const clamp = (value: number, low: number, high: number) => Math.min(Math.max(value, low), high);

/** Draws the bars on a canvas and moves them under the hand: drag, flick, pinch, wheel and keys. */
export class KLine {
    private readonly context: CanvasRenderingContext2D;
    private readonly observer: ResizeObserver;
    private readonly schemes = [
        window.matchMedia('(prefers-color-scheme: dark)'),
        window.matchMedia('(prefers-contrast: more)'),
    ];
    private readonly motionQuery = window.matchMedia('(prefers-reduced-motion: reduce)');
    private reduced = prefersReducedMotion();
    private theme: Theme;
    private width = 0;
    private height = 0;
    private layout: Layout = layoutFor(0, 0, 0);
    private data: ChartData = { bars: [], averages: [], timeframe: 'D', market: 'tw' };

    private slot = 8;
    private offset = 0;
    /** Whether the user picked the zoom, which new data then keeps. */
    private zoomed = false;
    private motion: Motion | null = null;
    private zoom: { spring: Spring; position: number; x: number } | null = null;

    private readonly low = new Spring(0, { response: 0.35 });
    private readonly high = new Spring(0, { response: 0.35 });
    private readonly volume = new Spring(0, { response: 0.35 });
    private fitted = false;

    /** Where a mouse hovers or a finger scrubs. The crosshair follows it. */
    private point: Point | null = null;
    /** The bar the keyboard or a tap chose, which keeps the crosshair while nothing points. */
    private pinned: { index: number; y: number | null } | null = null;
    private cursor: { index: number; y: number | null } | null = null;
    private cursorIndex: number | null = null;
    private away = false;

    private readonly pointers = new Map<number, Point>();
    private drag: Drag | null = null;
    private pinch: { distance: number; slot: number; position: number } | null = null;
    private scrubbing = false;
    private pressTimer = 0;

    private frame = 0;
    private lastFrame = 0;

    constructor(
        private readonly canvas: HTMLCanvasElement,
        private readonly listeners: Listeners,
    ) {
        this.context = canvas.getContext('2d')!;
        this.theme = readTheme(canvas);
        this.observer = new ResizeObserver(() => this.resize());
        this.observer.observe(canvas);

        canvas.addEventListener('pointerdown', this.pointerDown);
        canvas.addEventListener('pointermove', this.pointerMove);
        canvas.addEventListener('pointerup', this.pointerUp);
        canvas.addEventListener('pointercancel', this.pointerCancel);
        canvas.addEventListener('pointerleave', this.pointerLeave);
        canvas.addEventListener('wheel', this.wheel, { passive: false });
        canvas.addEventListener('touchmove', this.touchMove, { passive: false });
        this.schemes.forEach((query) => query.addEventListener('change', this.restyle));
        this.motionQuery.addEventListener('change', this.motionChanged);
    }

    destroy() {
        cancelAnimationFrame(this.frame);
        window.clearTimeout(this.pressTimer);
        this.observer.disconnect();

        const canvas = this.canvas;
        canvas.removeEventListener('pointerdown', this.pointerDown);
        canvas.removeEventListener('pointermove', this.pointerMove);
        canvas.removeEventListener('pointerup', this.pointerUp);
        canvas.removeEventListener('pointercancel', this.pointerCancel);
        canvas.removeEventListener('pointerleave', this.pointerLeave);
        canvas.removeEventListener('wheel', this.wheel);
        canvas.removeEventListener('touchmove', this.touchMove);
        this.schemes.forEach((query) => query.removeEventListener('change', this.restyle));
        this.motionQuery.removeEventListener('change', this.motionChanged);
    }

    setData(data: ChartData) {
        if (data.timeframe !== this.data.timeframe) {
            this.motion = null;
            this.zoom = null;
            this.zoomed = false;
            this.offset = 0;
            this.pinned = null;
            this.fitted = false;
        }

        this.data = data;

        if (this.pinned && this.pinned.index >= data.bars.length) {
            this.pinned = null;
        }

        this.relayout();
        this.animate();
    }

    /** Zooms by `factor` around the crosshair, or else the newest bar in view. */
    zoomBy(factor: number) {
        const count = this.data.bars.length;

        if (count === 0) {
            return;
        }

        const target = clamp((this.zoom?.spring.target ?? this.slot) * factor, MIN_SLOT, MAX_SLOT);
        const x = this.cursor ? barX(this.cursor.index, count, this.view, this.layout) : this.layout.plotRight;
        const position = positionAt(x, count, this.view, this.layout);
        this.motion = null;
        this.zoomed = true;

        if (this.reduced) {
            this.zoom = null;
            this.zoomAround(target, position, x);
        } else {
            const spring = this.zoom?.spring ?? new Spring(this.slot, { response: 0.3 });
            spring.target = target;
            spring.precision = 0.01;
            this.zoom = { spring, position, x };
        }

        this.animate();
    }

    /** Scrolls back to the newest bar. */
    toNewest() {
        this.zoom = null;
        this.springTo(0, 0);
        this.animate();
    }

    /** Handles a key pressed on the chart, and says whether it was one of the chart's. */
    key({ key, shiftKey }: { key: string; shiftKey: boolean }) {
        const count = this.data.bars.length;

        if (count === 0) {
            return false;
        }

        // The pin changes at once, while the cursor waits for the next frame.
        const shown = this.pinned?.index ?? this.cursor?.index;
        const current = shown ?? clamp(Math.floor(count - 1 - this.offset), 0, count - 1);
        const step = shiftKey ? 10 : 1;

        switch (key) {
            case 'ArrowLeft':
                this.pin(shown === undefined ? current : current - step);
                return true;
            case 'ArrowRight':
                this.pin(shown === undefined ? current : current + step);
                return true;
            case 'Home':
                this.pin(0);
                return true;
            case 'End':
                this.pin(count - 1);
                return true;
            case '+':
            case '=':
                this.zoomBy(1.25);
                return true;
            case '-':
            case '_':
                this.zoomBy(0.8);
                return true;
            case 'Escape':
                if (!this.pinned) {
                    return false;
                }

                this.pinned = null;
                this.animate();
                return true;
            default:
                return false;
        }
    }

    private get view() {
        return { slot: this.slot, offset: this.offset };
    }

    private get plotWidth() {
        return this.layout.plotRight - this.layout.plotLeft;
    }

    private maxOffset() {
        return maxOffset(this.data.bars.length, this.view, this.layout);
    }

    /** Past either end, the chart moves less than the hand, as a scroll view's content does. */
    private band(offset: number) {
        const max = this.maxOffset();

        if (this.reduced) {
            return clamp(offset, 0, max);
        }

        if (offset < 0) {
            return -rubberband(-offset * this.slot, this.plotWidth) / this.slot;
        }

        return offset > max ? max + rubberband((offset - max) * this.slot, this.plotWidth) / this.slot : offset;
    }

    /** The offset that `band` turns into `offset`, to pick up a drag in the middle of a bounce. */
    private unband(offset: number) {
        const max = this.maxOffset();

        if (offset < 0) {
            return -unrubberband(-offset * this.slot, this.plotWidth) / this.slot;
        }

        return offset > max ? max + unrubberband((offset - max) * this.slot, this.plotWidth) / this.slot : offset;
    }

    private zoomAround(slot: number, position: number, x: number, resist = false) {
        this.slot = slot;
        const offset = offsetPlacing(position, x, this.data.bars.length, slot, this.layout);
        this.offset = resist ? this.band(offset) : clamp(offset, 0, this.maxOffset());
    }

    private springTo(target: number, velocity: number) {
        if (this.reduced) {
            this.motion = null;
            this.offset = target;
            return;
        }

        const spring = new Spring(this.offset, { response: 0.45 });
        spring.target = target;
        spring.velocity = velocity;
        spring.precision = 0.005;
        this.motion = { spring };
    }

    /** Moves the crosshair to a bar, scrolling just enough to keep it in view. */
    private pin(index: number) {
        const count = this.data.bars.length;
        const target = clamp(index, 0, count - 1);
        this.pinned = { index: target, y: null };
        this.point = null;

        const x = barX(target, count, this.view, this.layout);
        const left = this.layout.plotLeft + this.slot;
        const right = this.layout.plotRight - this.slot;

        if (x < left || x > right) {
            const offset = offsetPlacing(target, x < left ? left : right, count, this.slot, this.layout);
            this.zoom = null;
            this.springTo(clamp(offset, 0, this.maxOffset()), 0);
        }

        this.animate();
    }

    private local(event: MouseEvent): Point {
        const rect = this.canvas.getBoundingClientRect();

        return { x: event.clientX - rect.left, y: event.clientY - rect.top };
    }

    private startDrag(pointer: number, x: number, moved = false) {
        this.drag = {
            pointer,
            startX: x,
            startOffset: this.unband(this.offset),
            moved,
            samples: [{ time: performance.now(), offset: this.offset }],
        };
    }

    private readonly pointerDown = (event: PointerEvent) => {
        if (event.pointerType === 'mouse' && event.button !== 0) {
            return;
        }

        this.canvas.setPointerCapture(event.pointerId);
        const point = this.local(event);
        this.pointers.set(event.pointerId, point);
        // A touch stops the chart where it is, even mid-flick or mid-bounce.
        this.motion = null;
        this.zoom = null;

        if (this.pointers.size === 1) {
            this.startDrag(event.pointerId, point.x);

            if (event.pointerType === 'touch') {
                window.clearTimeout(this.pressTimer);
                this.pressTimer = window.setTimeout(() => this.scrub(event.pointerId), LONG_PRESS);
            }
        } else if (this.pointers.size === 2) {
            this.startPinch();
        }

        this.animate();
    };

    private readonly pointerMove = (event: PointerEvent) => {
        const point = this.local(event);
        const pointer = this.pointers.get(event.pointerId);

        if (!pointer) {
            if (event.pointerType !== 'touch') {
                this.point = point;
                this.pinned = null;
                this.animate();
            }

            return;
        }

        pointer.x = point.x;
        pointer.y = point.y;

        if (this.pinch) {
            this.movePinch();
        } else if (this.scrubbing) {
            this.point = point;
        } else if (this.drag?.pointer === event.pointerId) {
            const drag = this.drag;

            if (
                !drag.moved &&
                Math.abs(point.x - drag.startX) > SLOP[event.pointerType === 'touch' ? 'touch' : 'mouse']
            ) {
                drag.moved = true;
                drag.startX = point.x;
                window.clearTimeout(this.pressTimer);

                // A finger that pans has let go of the bar it tapped.
                if (event.pointerType === 'touch') {
                    this.pinned = null;
                }
            }

            if (drag.moved) {
                this.offset = this.band(drag.startOffset + (point.x - drag.startX) / this.slot);
                const time = performance.now();
                drag.samples = [
                    ...drag.samples.filter((sample) => time - sample.time < 200),
                    { time, offset: this.offset },
                ];
            }

            if (event.pointerType !== 'touch') {
                this.point = point;
            }
        }

        this.animate();
    };

    private readonly pointerUp = (event: PointerEvent) => {
        if (!this.pointers.delete(event.pointerId)) {
            return;
        }

        window.clearTimeout(this.pressTimer);
        const point = this.local(event);

        if (this.pinch) {
            const [rest] = this.pointers;

            // A finger that stays down carries on as a drag.
            this.pinch = null;

            if (rest) {
                this.startDrag(rest[0], rest[1].x, true);
            } else {
                this.settle(0);
            }
        } else if (this.scrubbing) {
            this.scrubbing = false;
            this.point = null;
        } else if (this.drag?.pointer === event.pointerId) {
            const drag = this.drag;
            this.drag = null;

            if (drag.moved) {
                this.settle(this.velocity(drag));
            } else if (event.pointerType === 'touch') {
                this.tap(point);
            }
        }

        if (event.pointerType !== 'touch') {
            const inside = point.x >= 0 && point.y >= 0 && point.x <= this.width && point.y <= this.height;
            this.point = inside ? point : null;
        }

        this.animate();
    };

    /** The browser took the touch over, as when the page scrolls. */
    private readonly pointerCancel = (event: PointerEvent) => {
        this.pointers.delete(event.pointerId);
        window.clearTimeout(this.pressTimer);
        this.scrubbing = false;
        this.pinch = null;
        this.point = null;

        if (this.drag?.pointer === event.pointerId) {
            this.drag = null;
            this.settle(0);
        }

        this.animate();
    };

    private readonly pointerLeave = (event: PointerEvent) => {
        if (event.pointerType !== 'touch' && !this.pointers.has(event.pointerId)) {
            this.point = null;
            this.animate();
        }
    };

    /** Keeps the page still while a finger scrubs or pinches. */
    private readonly touchMove = (event: TouchEvent) => {
        if (this.scrubbing || this.pinch) {
            event.preventDefault();
        }
    };

    private readonly wheel = (event: WheelEvent) => {
        const count = this.data.bars.length;

        if (count === 0) {
            return;
        }

        const unit = event.deltaMode === 1 ? 16 : event.deltaMode === 2 ? this.width : 1;
        const dx = (event.shiftKey && !event.deltaX ? event.deltaY : event.deltaX) * unit;
        const dy = event.deltaY * unit;
        const { x } = this.local(event);

        if (event.ctrlKey || event.metaKey) {
            // A pinch on a trackpad arrives as a wheel with the control key held.
            this.motion = null;
            this.zoom = null;
            this.zoomed = true;
            const position = positionAt(x, count, this.view, this.layout);
            this.zoomAround(clamp(this.slot * Math.exp(-dy * 0.01), MIN_SLOT, MAX_SLOT), position, x);
        } else if (event.shiftKey || Math.abs(dx) > Math.abs(dy)) {
            this.motion = null;
            this.zoom = null;
            this.offset = clamp(this.offset - dx / this.slot, 0, this.maxOffset());
        } else {
            // Scrolling up and down stays the page's.
            return;
        }

        event.preventDefault();
        this.animate();
    };

    private startPinch() {
        const [a, b] = this.pointers.values();
        const middle = (a.x + b.x) / 2;
        window.clearTimeout(this.pressTimer);
        this.drag = null;
        this.scrubbing = false;
        this.point = null;
        this.pinned = null;
        this.zoomed = true;
        this.pinch = {
            distance: Math.max(Math.hypot(a.x - b.x, a.y - b.y), 1),
            slot: this.slot,
            position: positionAt(middle, this.data.bars.length, this.view, this.layout),
        };
    }

    private movePinch() {
        const pinch = this.pinch!;
        const [a, b] = this.pointers.values();

        if (!a || !b) {
            return;
        }

        const distance = Math.max(Math.hypot(a.x - b.x, a.y - b.y), 1);
        const slot = clamp((pinch.slot * distance) / pinch.distance, MIN_SLOT, MAX_SLOT);
        this.zoomAround(slot, pinch.position, (a.x + b.x) / 2, true);
    }

    private scrub(pointer: number) {
        const point = this.pointers.get(pointer);

        if (!point || this.drag?.moved || this.pinch) {
            return;
        }

        this.scrubbing = true;
        this.drag = null;
        this.pinned = null;
        this.point = { ...point };
        this.animate();
    }

    /** A tap shows the crosshair on a bar, and the next tap hides it. */
    private tap({ x, y }: Point) {
        const count = this.data.bars.length;
        const index = indexAt(x, count, this.view, this.layout);

        if (this.pinned || index < 0 || index >= count || x > this.layout.plotRight) {
            this.pinned = null;
        } else {
            this.pinned = { index, y };
        }
    }

    /** How fast the chart moved in the last moments of a drag, in bars a second. */
    private velocity(drag: Drag) {
        const now = performance.now();
        const recent = drag.samples.filter((sample) => now - sample.time < 100);
        const first = recent[0];
        const last = recent.at(-1);

        if (!first || !last || last.time === first.time) {
            return 0;
        }

        return ((last.offset - first.offset) * 1000) / (last.time - first.time);
    }

    /** Lets go: a flick coasts to a stop, and an end pulled past springs back. */
    private settle(velocity: number) {
        const max = this.maxOffset();

        if (this.offset < 0 || this.offset > max) {
            this.springTo(clamp(this.offset, 0, max), velocity);
        } else if (Math.abs(velocity * this.slot) > 40) {
            this.motion = { decay: new Decay(velocity * this.slot) };
        }
    }

    private resize() {
        const rect = this.canvas.getBoundingClientRect();
        const ratio = window.devicePixelRatio || 1;
        this.width = rect.width;
        this.height = rect.height;
        this.canvas.width = Math.round(rect.width * ratio);
        this.canvas.height = Math.round(rect.height * ratio);
        this.context.setTransform(ratio, 0, 0, ratio, 0, 0);
        this.relayout();
        this.animate();
    }

    private readonly restyle = () => {
        this.theme = readTheme(this.canvas);
        this.relayout();
        this.animate();
    };

    private readonly motionChanged = () => {
        this.reduced = this.motionQuery.matches;
    };

    /** Sizes the price axis for the widest label, and fits the bars across until the user zooms. */
    private relayout() {
        const { bars, timeframe, market } = this.data;
        let high = 0;
        let volumeWidth = 0;

        this.context.font = `500 11px ${this.theme.font}`;

        for (const bar of bars) {
            high = Math.max(high, bar.high);
            // A compact volume such as 1.2億 can be narrower than a smaller one such as 8681.6萬.
            volumeWidth = Math.max(volumeWidth, this.context.measureText(volumeLabel(bar.volume, market)).width);
        }

        const widest = Math.max(this.context.measureText(formatPrice(high)).width, volumeWidth);
        this.layout = layoutFor(this.width, this.height, Math.max(48, Math.ceil(widest) + 18));

        if (!this.zoomed) {
            // A narrow screen shows fewer bars rather than candles too thin to read.
            const readable = timeframe === '1m' || timeframe === '5m' ? 3 : 6;
            this.slot = clamp(this.plotWidth / Math.min(fitting[timeframe], Math.max(bars.length, 1)), readable, 24);
        }

        this.offset = clamp(this.offset, 0, this.maxOffset());
    }

    private animate() {
        if (!this.frame) {
            this.lastFrame = 0;
            this.frame = requestAnimationFrame(this.tick);
        }
    }

    private readonly tick = (now: number) => {
        const seconds = this.lastFrame ? clamp((now - this.lastFrame) / 1000, 0, 1 / 15) : 1 / 60;
        this.frame = 0;
        this.lastFrame = now;
        let moving = false;

        if (this.zoom) {
            const settled = this.zoom.spring.step(seconds);
            this.zoomAround(this.zoom.spring.value, this.zoom.position, this.zoom.x);
            moving = !settled;

            if (settled) {
                this.zoom = null;
            }
        }

        if (this.motion && 'decay' in this.motion) {
            const decay = this.motion.decay;
            this.offset += decay.step(seconds) / this.slot;
            const max = this.maxOffset();

            if (this.offset < 0 || this.offset > max) {
                // The flick carries past the end, and a spring brings it back.
                this.springTo(clamp(this.offset, 0, max), decay.velocity / this.slot);
            } else if (decay.done) {
                this.motion = null;
            }
        } else if (this.motion) {
            const settled = this.motion.spring.step(seconds);
            this.offset = this.motion.spring.value;

            if (settled) {
                this.motion = null;
            }
        }

        moving = this.fit(seconds) || this.motion !== null || moving;
        this.updateCursor();
        this.render();

        if (moving && this.frame === 0) {
            this.frame = requestAnimationFrame(this.tick);
        }
    };

    /** Moves the price and volume scales toward what's in view, and says whether they're still moving. */
    private fit(seconds: number) {
        const { bars, averages } = this.data;
        const extent = bars.length ? extentOf(bars, averages, visibleRange(bars.length, this.view, this.layout)) : null;

        if (!extent) {
            return false;
        }

        const springs = [
            [this.low, extent.prices.low],
            [this.high, extent.prices.high],
            [this.volume, extent.volume],
        ] as const;
        const span = extent.prices.high - extent.prices.low;

        for (const [spring, target] of springs) {
            spring.target = target;
            spring.precision = (spring === this.volume ? extent.volume : span) / 2000;
        }

        if (!this.fitted || this.reduced) {
            springs.forEach(([spring, target]) => spring.snap(target));
            this.fitted = true;
            return false;
        }

        return springs.map(([spring]) => spring.step(seconds)).includes(false);
    }

    private updateCursor() {
        const count = this.data.bars.length;
        let cursor: typeof this.cursor = null;

        if (this.point && this.point.x <= this.layout.plotRight) {
            const index = indexAt(this.point.x, count, this.view, this.layout);
            cursor = index >= 0 && index < count ? { index, y: this.point.y } : null;
        } else if (this.pinned) {
            // A pinned bar scrolled out of view hands the readout back to the newest bar until it returns.
            const x = barX(this.pinned.index, count, this.view, this.layout);
            cursor = x >= this.layout.plotLeft && x <= this.layout.plotRight ? this.pinned : null;
        }

        this.cursor = cursor;
        const index = cursor?.index ?? null;

        if (index !== this.cursorIndex) {
            this.cursorIndex = index;
            this.listeners.cursor(index);
        }

        const away = this.offset > 1.5;

        if (away !== this.away) {
            this.away = away;
            this.listeners.away(away);
        }
    }

    private render() {
        draw(
            this.context,
            {
                width: this.width,
                height: this.height,
                bars: this.data.bars,
                averages: this.data.averages,
                view: this.view,
                prices: { low: this.low.value, high: this.high.value },
                volumeMax: Math.max(this.volume.value, 1),
                market: this.data.market,
                cursor: this.cursor,
                timeframe: this.data.timeframe,
                theme: this.theme,
            },
            this.layout,
        );
    }
}

function readTheme(element: HTMLElement): Theme {
    const style = getComputedStyle(element);
    const value = (name: string) => style.getPropertyValue(name).trim();

    return {
        up: value('--chart-up'),
        down: value('--chart-down'),
        flat: value('--color-secondary'),
        upFill: value('--color-up-fill'),
        downFill: value('--color-down-fill'),
        grid: value('--chart-grid'),
        crosshair: value('--chart-crosshair'),
        text: value('--color-secondary'),
        label: value('--color-label'),
        surface: value('--color-surface'),
        font: style.fontFamily,
        averages: { 5: value('--chart-ma-5'), 20: value('--chart-ma-20'), 60: value('--chart-ma-60') },
    };
}
