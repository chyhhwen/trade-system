import { Link, usePage } from '@inertiajs/react';
import { useEffect, useRef, useState } from 'react';

import laravel from '../../images/laravel.svg';
import sky from '../../images/sky.webp';
import { BrandMark } from '../components/icons';
import { buttonClass } from '../ui';

interface Props {
    laravelVersion: string;
}

const points = [
    ['真實股價', '每天收盤後匯入證交所的上市股價，照它撮合委託。'],
    ['虛擬資金', '新帳號有 1,000,000 元，賠了也不會少真的錢。'],
    ['K 線與均線', '拖曳、縮放走勢，看 5 日、20 日、60 日均線。'],
];

export default function Welcome({ laravelVersion }: Props) {
    const { user } = usePage().props.auth;

    return (
        <div className="relative flex min-h-dvh flex-col overflow-hidden">
            <Terrain />
            {/* Fades the terrain behind the headline, so the text stays readable over it. */}
            <div
                aria-hidden
                className="pointer-events-none absolute inset-0 bg-[radial-gradient(ellipse_55%_40%_at_50%_48%,var(--color-canvas)_40%,transparent_100%)]"
            />

            <header className="relative mx-auto flex w-full max-w-6xl items-center justify-between px-4 py-5 sm:px-6">
                <span className="flex items-center gap-2 font-semibold tracking-[-0.01em]">
                    <BrandMark className="size-7" />
                    小小貿易系統
                </span>
                {!user && (
                    <Link href="/login" className={buttonClass({ tone: 'plain', size: 'sm' })}>
                        登入
                    </Link>
                )}
            </header>

            <main className="relative mx-auto flex w-full max-w-3xl flex-1 flex-col items-center justify-center gap-8 px-6 py-16 text-center">
                <div className="flex flex-col gap-4">
                    <h1 className="flex flex-col text-[min(2.5rem,10vw)] leading-[1.1] font-bold tracking-[-0.02em] sm:text-7xl">
                        {/* Each line stays whole, so a phrase never breaks in the middle. */}
                        <span className="whitespace-nowrap">練習台股，</span>
                        <span className="whitespace-nowrap">不用拿真錢冒險。</span>
                    </h1>
                    <p className="mx-auto max-w-xl text-lg text-balance text-secondary sm:text-xl">
                        用一百萬虛擬資金買賣上市股票和 ETF，照證交所的真實股價成交。
                    </p>
                </div>
                <div className="flex flex-wrap justify-center gap-3">
                    {user ? (
                        <Link href="/dashboard" className={buttonClass()}>
                            進入系統
                        </Link>
                    ) : (
                        <>
                            <Link href="/register" className={buttonClass()}>
                                免費註冊
                            </Link>
                            <Link href="/login" className={buttonClass({ tone: 'tinted' })}>
                                我有帳號
                            </Link>
                        </>
                    )}
                </div>
                <ul className="grid w-full gap-3 pt-6 text-left sm:grid-cols-3">
                    {points.map(([title, text]) => (
                        <li key={title} className="material-float flex flex-col gap-1 rounded-2xl px-5 py-4">
                            <span className="font-semibold">{title}</span>
                            <span className="text-sm text-secondary">{text}</span>
                        </li>
                    ))}
                </ul>
            </main>

            <footer className="relative flex items-center justify-center gap-2 pb-6 text-xs text-secondary">
                <img src={laravel} alt="" className="h-4 w-auto opacity-70" />
                以 Laravel for Rust v{laravelVersion} 打造
            </footer>
        </div>
    );
}

/** Draws the WebGPU terrain, keeping the sky image for browsers without WebGPU. */
function Terrain() {
    const canvas = useRef<HTMLCanvasElement>(null);
    const [rendering, setRendering] = useState(false);

    useEffect(() => {
        let stop: (() => void) | undefined;
        let cancelled = false;

        import('../welcome/terrain')
            .then(({ renderTerrain }) => renderTerrain(canvas.current!))
            .then((dispose) => {
                if (cancelled) return dispose();
                stop = dispose;
                setRendering(true);
            })
            .catch(() => undefined);

        return () => {
            cancelled = true;
            stop?.();
        };
    }, []);

    return (
        <>
            {!rendering && (
                <div
                    className="absolute inset-0 bg-cover bg-top bg-no-repeat opacity-15"
                    style={{ backgroundImage: `url(${sky})` }}
                />
            )}
            <canvas ref={canvas} aria-hidden className="pointer-events-none absolute inset-0 size-full" />
        </>
    );
}
