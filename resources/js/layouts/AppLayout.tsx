import { Link, router, usePage } from '@inertiajs/react';
import { type ReactNode, useEffect, useState } from 'react';

import {
    AssetsIcon,
    BrandMark,
    CandlesIcon,
    ChevronLeftIcon,
    CloseIcon,
    OrdersIcon,
    StarIcon,
} from '../components/icons';
import { marketUrl } from '../components/MarketSwitch';
import type { Market } from '../types/models';

interface Props {
    title: ReactNode;
    /** A line under the title. */
    subtitle?: ReactNode;
    /** Goes up a level, as from a stock back to the list. */
    back?: { href: string; label: string };
    /** Sits beside the title, such as a watch button. */
    accessory?: ReactNode;
    /** The market the page is about, which the links keep. */
    market?: Market;
    children: ReactNode;
}

const links = [
    { href: '/dashboard', label: '資產', icon: () => <AssetsIcon /> },
    { href: '/stocks', label: '股票', icon: () => <CandlesIcon /> },
    { href: '/stocks?watched=true', label: '自選', icon: (active: boolean) => <StarIcon filled={active} /> },
    { href: '/orders', label: '委託', icon: () => <OrdersIcon /> },
];

export default function AppLayout({ title, subtitle, back, accessory, market = 'tw', children }: Props) {
    const { url, props } = usePage();
    const current = url.includes('watched=true')
        ? '/stocks?watched=true'
        : links.find((link) => url.startsWith(link.href))?.href;
    const hrefFor = (href: string) => (market === 'us' ? marketUrl(href, market) : href);

    return (
        <div className="flex min-h-dvh flex-col">
            <header className="material-bar scroll-edge sticky top-0 z-30">
                <div className="mx-auto flex h-14 max-w-6xl items-center gap-6 px-4 sm:px-6">
                    <Link href="/dashboard" className="flex items-center gap-2 font-semibold tracking-[-0.01em]">
                        <BrandMark className="size-7" />
                        小小貿易系統
                    </Link>
                    <nav aria-label="主要" className="hidden items-center gap-1 md:flex">
                        {links.map((link) => (
                            <Link
                                key={link.href}
                                href={hrefFor(link.href)}
                                aria-current={link.href === current ? 'page' : undefined}
                                className="pressable rounded-full px-3.5 py-1.5 text-sm font-medium text-secondary hover:text-label aria-[current]:bg-fill aria-[current]:text-label"
                            >
                                {link.label}
                            </Link>
                        ))}
                    </nav>
                    <div className="ml-auto flex items-center gap-3 text-sm">
                        {props.live && (
                            <span
                                title="盤中照富果的即時行情撮合"
                                className="hidden items-center gap-1.5 rounded-full bg-fill px-2.5 py-1 text-xs font-medium sm:inline-flex"
                            >
                                <span aria-hidden className="size-1.5 rounded-full bg-up-fill" />
                                即時模式
                            </span>
                        )}
                        <span className="hidden text-secondary sm:inline">{props.auth.user?.name}</span>
                        <Link
                            href="/logout"
                            method="post"
                            as="button"
                            className="pressable cursor-pointer rounded-full px-3 py-1.5 font-medium text-accent hover:bg-fill"
                        >
                            登出
                        </Link>
                    </div>
                </div>
            </header>

            <Toast />

            <main className="mx-auto flex w-full max-w-6xl flex-1 flex-col gap-6 px-4 pt-6 pb-10 sm:px-6 sm:pt-8">
                <div className="flex flex-col gap-1">
                    {back && (
                        <Link
                            href={back.href}
                            className="pressable -ml-1.5 flex w-fit items-center gap-0.5 rounded-full py-1 pr-2.5 pl-1 text-[0.9375rem] text-accent hover:bg-fill"
                        >
                            <ChevronLeftIcon className="text-lg" />
                            {back.label}
                        </Link>
                    )}
                    <div className="flex min-w-0 items-center gap-3">
                        <h1 className="min-w-0 text-[1.75rem] leading-tight font-bold tracking-[-0.01em] sm:text-[2rem]">
                            {title}
                        </h1>
                        {accessory}
                    </div>
                    {subtitle && <p className="text-[0.9375rem] text-secondary">{subtitle}</p>}
                </div>
                {children}
            </main>

            <footer className="border-t border-separator pb-24 md:pb-0">
                <div className="mx-auto flex max-w-6xl flex-col gap-2 px-4 py-6 text-xs leading-relaxed text-secondary sm:px-6">
                    <p>這是模擬交易，用虛擬的錢練習，不會真的下單，也不是投資建議。</p>
                    <p>
                        股價資料：金融監督管理委員會證券期貨局／臺灣證券交易所 {new Date().getFullYear()}{' '}
                        上市個股日成交資訊。此開放資料依政府資料開放授權條款 (Open Government Data License)
                        進行公眾釋出，使用者於遵守本條款各項規定之前提下，得利用之。政府資料開放授權條款：
                        <a
                            href="https://data.gov.tw/license"
                            className="text-accent underline-offset-4 hover:underline"
                        >
                            https://data.gov.tw/license
                        </a>
                    </p>
                    {props.live && <p>即時行情與 K 線：富果行情 API，只限申請金鑰的人自己使用，不提供給其他人。</p>}
                    {props.usMarket && (
                        <p>美股股價與 K 線：Massive 免費方案的盤後資料，只限申請金鑰的人自己使用，不提供給其他人。</p>
                    )}
                </div>
            </footer>

            <nav
                aria-label="主要"
                className="material-bar fixed inset-x-0 bottom-0 z-30 shadow-[0_-1px_0_var(--color-separator)] md:hidden"
            >
                <div className="mx-auto grid max-w-md grid-cols-4 px-2 pt-1.5 pb-[max(0.5rem,env(safe-area-inset-bottom))]">
                    {links.map(({ href, label, icon }) => (
                        <Link
                            key={href}
                            href={hrefFor(href)}
                            aria-current={href === current ? 'page' : undefined}
                            className="pressable flex flex-col items-center gap-0.5 rounded-xl py-1 text-[0.6875rem] font-medium text-secondary aria-[current]:text-accent"
                        >
                            <span className="text-[1.5rem] leading-none">{icon(href === current)}</span>
                            {label}
                        </Link>
                    ))}
                </div>
            </nav>
        </div>
    );
}

/** The latest flash message, floating under the header until it times out or is closed. */
function Toast() {
    const { flash } = usePage();
    const [initial] = useState(flash);
    const [toast, setToast] = useState(flash.toast ? { id: 1, text: flash.toast, leaving: false } : null);
    const [paused, setPaused] = useState(false);

    // Inertia raises this for each visit that brings flash data, but not when deferred props load.
    useEffect(
        () =>
            router.on('flash', (event) => {
                const { toast: text } = event.detail.flash;

                if (event.detail.flash !== initial && text) {
                    setToast((toast) => ({ id: (toast?.id ?? 0) + 1, text, leaving: false }));
                }
            }),
        [initial],
    );

    const id = toast?.id;

    useEffect(() => {
        if (id === undefined || paused) {
            return;
        }

        const timer = window.setTimeout(() => setToast((toast) => toast && { ...toast, leaving: true }), 6000);

        return () => window.clearTimeout(timer);
    }, [id, paused]);

    if (!toast) {
        return null;
    }

    return (
        <div className="pointer-events-none fixed inset-x-0 top-[4.25rem] z-40 flex justify-center px-4">
            <div
                key={toast.id}
                role="status"
                onPointerEnter={() => setPaused(true)}
                onPointerLeave={() => setPaused(false)}
                onFocus={() => setPaused(true)}
                onBlur={() => setPaused(false)}
                onAnimationEnd={() => toast.leaving && setToast(null)}
                className={`material-float pointer-events-auto flex max-w-lg origin-top items-center gap-3 rounded-full py-2 pr-2 pl-5 text-[0.9375rem] font-medium ${toast.leaving ? 'animate-dematerialize' : 'animate-materialize'}`}
            >
                {toast.text}
                <button
                    type="button"
                    aria-label="關閉"
                    onClick={() => setToast({ ...toast, leaving: true })}
                    className="pressable inline-flex size-7 shrink-0 cursor-pointer items-center justify-center rounded-full text-secondary hover:bg-fill"
                >
                    <CloseIcon />
                </button>
            </div>
        </div>
    );
}
