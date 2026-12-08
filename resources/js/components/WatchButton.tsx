import { Link } from '@inertiajs/react';

import type { Stock } from '../types/models';
import { StarIcon } from './icons';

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
            className={`pressable relative z-10 -m-1.5 inline-flex size-9 cursor-pointer items-center justify-center rounded-full text-xl hover:bg-fill ${watched ? 'text-star' : 'text-secondary'}`}
        >
            <StarIcon filled={watched} />
        </Link>
    );
}
