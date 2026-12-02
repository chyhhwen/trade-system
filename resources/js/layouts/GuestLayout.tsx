import { Link } from '@inertiajs/react';
import type { ReactNode } from 'react';

interface Props {
    title: string;
    children: ReactNode;
}

export default function GuestLayout({ title, children }: Props) {
    return (
        <main className="flex min-h-screen flex-col items-center justify-center gap-6 bg-zinc-50 px-6 py-12">
            <Link href="/" className="text-lg font-semibold text-zinc-900">
                小小貿易系統
            </Link>
            <section className="flex w-full max-w-sm flex-col gap-5 rounded-lg border border-zinc-200 bg-white p-6">
                <h1 className="text-xl font-semibold text-zinc-900">{title}</h1>
                {children}
            </section>
        </main>
    );
}
