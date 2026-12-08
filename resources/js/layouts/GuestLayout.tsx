import { Link } from '@inertiajs/react';
import type { ReactNode } from 'react';

import { BrandMark } from '../components/icons';

interface Props {
    title: string;
    subtitle?: string;
    children: ReactNode;
}

export default function GuestLayout({ title, subtitle, children }: Props) {
    return (
        <main className="flex min-h-dvh flex-col items-center justify-center gap-8 px-4 py-12">
            <Link href="/" className="flex items-center gap-2.5 text-lg font-semibold tracking-[-0.01em]">
                <BrandMark className="size-9" />
                小小貿易系統
            </Link>
            <section className="card flex w-full max-w-sm flex-col gap-6 p-6 sm:p-8">
                <div className="flex flex-col gap-1">
                    <h1 className="text-2xl font-bold tracking-[-0.01em]">{title}</h1>
                    {subtitle && <p className="text-[0.9375rem] text-secondary">{subtitle}</p>}
                </div>
                {children}
            </section>
        </main>
    );
}
