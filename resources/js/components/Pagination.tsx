import { Link } from '@inertiajs/react';

import type { Paginated } from '../types/models';

export default function Pagination({ page }: { page: Paginated<unknown> }) {
    if (page.last_page === 1) {
        return null;
    }

    return (
        <nav aria-label="分頁" className="flex items-center gap-4 text-sm">
            {page.prev_page_url && (
                <Link href={page.prev_page_url} className="underline underline-offset-4">
                    上一頁
                </Link>
            )}
            <span className="text-zinc-600">
                第 {page.current_page} 頁，共 {page.last_page} 頁
            </span>
            {page.next_page_url && (
                <Link href={page.next_page_url} className="underline underline-offset-4">
                    下一頁
                </Link>
            )}
        </nav>
    );
}
