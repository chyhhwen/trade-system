import { type Ref, useEffect, useEffectEvent, useId, useImperativeHandle, useRef, useState } from 'react';

import type { Bar, Timeframe } from '../kline/bars';
import { KLine } from '../kline/chart';
import type { Average } from '../kline/draw';
import type { Market } from '../types/models';
import { ChevronRightIcon } from './icons';

export interface KLineHandle {
    zoom: (factor: number) => void;
}

interface Props {
    bars: Bar[];
    averages: Average[];
    timeframe: Timeframe;
    /** Decides the volume scale's units. */
    market: Market;
    /** Names the chart for assistive technology. */
    label: string;
    /** Fades the chart while other bars load in its place. */
    dimmed?: boolean;
    onCursorChange: (index: number | null) => void;
    ref?: Ref<KLineHandle>;
}

/** The candles on a canvas. The readout and the table say in words what it draws. */
export default function KLineChart({
    bars,
    averages,
    timeframe,
    market,
    label,
    dimmed = false,
    onCursorChange,
    ref,
}: Props) {
    const canvas = useRef<HTMLCanvasElement>(null);
    const chart = useRef<KLine>(null);
    const [away, setAway] = useState(false);
    const hint = useId();
    const cursorChanged = useEffectEvent((index: number | null) => onCursorChange(index));

    useEffect(() => {
        const kline = new KLine(canvas.current!, {
            cursor: (index) => cursorChanged(index),
            away: setAway,
        });
        chart.current = kline;

        return () => {
            kline.destroy();
            chart.current = null;
        };
    }, []);

    useEffect(() => {
        chart.current?.setData({ bars, averages, timeframe, market });
    }, [bars, averages, timeframe, market]);

    useImperativeHandle(ref, () => ({ zoom: (factor) => chart.current?.zoomBy(factor) }), []);

    return (
        <div className="relative">
            <div
                role="application"
                aria-label={label}
                aria-describedby={hint}
                tabIndex={0}
                onKeyDown={(event) => {
                    if (chart.current?.key(event)) {
                        event.preventDefault();
                    }
                }}
                className="h-[19rem] rounded-xl sm:h-[24rem]"
            >
                <canvas
                    ref={canvas}
                    aria-hidden
                    className={`block size-full cursor-crosshair touch-pan-y transition-opacity duration-200 select-none ${dimmed ? 'opacity-40' : ''}`}
                />
            </div>
            <p id={hint} className="sr-only">
                左右鍵一次移動一根，加上 Shift 一次十根，Home 和 End 跳到最舊和最新，加號和減號縮放，Esc 收起游標。
            </p>
            {away && (
                <button
                    type="button"
                    onClick={() => chart.current?.toNewest()}
                    className="material-float pressable absolute right-20 bottom-10 inline-flex h-8 animate-materialize cursor-pointer items-center gap-0.5 rounded-full pr-2 pl-3 text-[0.8125rem] font-semibold text-accent"
                >
                    回到最新
                    <ChevronRightIcon />
                </button>
            )}
        </div>
    );
}
