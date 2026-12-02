import { Link, usePage } from '@inertiajs/react';

export default function Dashboard() {
    const { user } = usePage().props.auth;

    return (
        <div className="min-h-screen bg-zinc-50 text-zinc-900">
            <header className="flex items-center justify-between border-b border-zinc-200 bg-white px-6 py-4">
                <span className="font-semibold">小小貿易系統</span>
                <div className="flex items-center gap-4 text-sm">
                    <span className="text-zinc-600">{user?.name}</span>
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
            <main className="px-6 py-10">
                <h1 className="text-xl font-semibold">歡迎，{user?.name}</h1>
            </main>
        </div>
    );
}
