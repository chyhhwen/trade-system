import { Link } from '@inertiajs/react';

import type { Paginated } from '../types/models';
import { buttonClass } from '../ui';
import { ChevronLeftIcon, ChevronRightIcon } from './icons';

export default function Pagination({ page }: { page: Paginated<unknown> }) {
    if (page.last_page === 1) {
        return null;
    }

    const step = buttonClass({ tone: 'tinted', size: 'sm' });

    return (
        <nav aria-label="分頁" className="flex items-center justify-center gap-3 text-sm">
            {page.prev_page_url ? (
                <Link href={page.prev_page_url} className={step}>
                    <ChevronLeftIcon className="-ml-1" />
                    上一頁
                </Link>
            ) : (
                <span aria-hidden className={`${step} invisible`}>
                    上一頁
                </span>
            )}
            <span className="min-w-24 text-center text-secondary tabular-nums">
                {page.current_page} / {page.last_page} 頁
            </span>
            {page.next_page_url ? (
                <Link href={page.next_page_url} className={step}>
                    下一頁
                    <ChevronRightIcon className="-mr-1" />
                </Link>
            ) : (
                <span aria-hidden className={`${step} invisible`}>
                    下一頁
                </span>
            )}
        </nav>
    );
}
