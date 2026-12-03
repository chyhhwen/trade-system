import { Link } from '@inertiajs/react';

import type { Stock } from '../types/models';

interface Props {
    stock: Stock;
    watched: boolean;
}

export default function WatchButton({ stock, watched }: Props) {
    const label = `${watched ? '從自選移除' : '加入自選'}：${stock.name}`;

    return (
        <Link
            href={`/stocks/${stock.code}/watch`}
            method={watched ? 'delete' : 'post'}
            as="button"
            preserveScroll
            aria-label={label}
            title={label}
            className="cursor-pointer text-lg leading-none text-amber-600"
        >
            {watched ? '★' : '☆'}
        </Link>
    );
}
