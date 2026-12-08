import { Link } from '@inertiajs/react';

import { buttonClass } from '../ui';

interface Props {
    error: {
        status: number;
        message: string;
    };
}

const explanations: Record<number, string> = {
    403: '你沒有權限看這個頁面。',
    404: '找不到這個頁面。',
    419: '頁面放太久過期了，請重新整理再試一次。',
    429: '操作太頻繁了，請稍等一下再試。',
    500: '伺服器出了問題，請稍後再試。',
    503: '網站暫時無法使用，請稍後再試。',
};

export default function Error({ error }: Props) {
    return (
        <main className="flex min-h-dvh flex-col items-center justify-center gap-3 px-6 text-center">
            <p className="text-7xl font-bold tracking-[-0.03em] text-secondary">{error.status}</p>
            <h1 className="text-xl font-semibold">{explanations[error.status] ?? error.message}</h1>
            <Link href="/" className={`${buttonClass({ tone: 'tinted' })} mt-4`}>
                回到首頁
            </Link>
        </main>
    );
}
