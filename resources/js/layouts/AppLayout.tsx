import { Link, usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';

interface Props {
    title: ReactNode;
    children: ReactNode;
}

const links = [
    { href: '/dashboard', label: '主頁' },
    { href: '/stocks', label: '股票' },
    { href: '/stocks?watched=true', label: '自選' },
    { href: '/orders', label: '委託' },
];

export default function AppLayout({ title, children }: Props) {
    const { url, props, flash } = usePage();
    const current = url.includes('watched=true')
        ? '/stocks?watched=true'
        : links.find((link) => url.startsWith(link.href))?.href;

    return (
        <div className="flex min-h-screen flex-col bg-zinc-50 text-zinc-900">
            <header className="flex flex-wrap items-center gap-x-8 gap-y-3 border-b border-zinc-200 bg-white px-6 py-4">
                <Link href="/dashboard" className="font-semibold">
                    小小貿易系統
                </Link>
                <nav className="flex gap-4 text-sm">
                    {links.map((link) => (
                        <Link
                            key={link.href}
                            href={link.href}
                            aria-current={link.href === current ? 'page' : undefined}
                            className="text-zinc-600 underline-offset-4 hover:text-zinc-900 aria-[current]:font-medium aria-[current]:text-zinc-900 aria-[current]:underline"
                        >
                            {link.label}
                        </Link>
                    ))}
                </nav>
                <div className="ml-auto flex items-center gap-4 text-sm">
                    <span className="text-zinc-600">{props.auth.user?.name}</span>
                    <Link
                        href="/logout"
                        method="post"
                        as="button"
                        className="cursor-pointer font-medium underline underline-offset-4"
                    >
                        登出
                    </Link>
                </div>
            </header>
            <main className="mx-auto flex w-full max-w-5xl flex-1 flex-col gap-6 px-6 py-8">
                {flash.toast && (
                    <p role="status" className="rounded-md border border-zinc-200 bg-white px-4 py-3 text-sm">
                        {flash.toast}
                    </p>
                )}
                <h1 className="text-xl font-semibold">{title}</h1>
                {children}
            </main>
            <footer className="flex flex-col gap-2 border-t border-zinc-200 px-6 py-6 text-xs text-zinc-600">
                <p>這是模擬交易，用虛擬的錢練習，不會真的下單，也不是投資建議。</p>
                <p>
                    股價資料：金融監督管理委員會證券期貨局／臺灣證券交易所 {new Date().getFullYear()}{' '}
                    上市個股日成交資訊。此開放資料依政府資料開放授權條款 (Open Government Data License)
                    進行公眾釋出，使用者於遵守本條款各項規定之前提下，得利用之。政府資料開放授權條款：
                    <a href="https://data.gov.tw/license" className="underline underline-offset-4">
                        https://data.gov.tw/license
                    </a>
                </p>
                {props.live && <p>即時行情：富果行情 API，只限申請金鑰的人自己使用，不提供給其他人。</p>}
            </footer>
        </div>
    );
}
