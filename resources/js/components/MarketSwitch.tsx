import { router, usePage } from '@inertiajs/react';

import type { Market } from '../types/models';
import SegmentedControl from './SegmentedControl';

const markets = [
    { value: 'tw', label: '台股' },
    { value: 'us', label: '美股' },
] as const;

/** The page's address for `market`, from its own: a search or a page number belongs to the other market's list. */
export function marketUrl(url: string, market: Market) {
    // Only the path and query matter, so any origin parses it, on the server too.
    const target = new URL(url, 'http://localhost');

    target.searchParams.delete('q');
    target.searchParams.delete('page');

    if (market === 'us') {
        target.searchParams.set('market', 'us');
    } else {
        target.searchParams.delete('market');
    }

    return target.pathname + target.search;
}

/** Moves the page between Taiwan's stocks and the US ones, once US stocks are on. */
export default function MarketSwitch({ market }: { market: Market }) {
    const { url, props } = usePage();

    if (!props.usMarket) {
        return null;
    }

    return (
        <div className="ml-auto w-32 shrink-0">
            <SegmentedControl
                label="市場"
                name="market"
                size="sm"
                segments={[...markets]}
                value={market}
                onChange={(chosen) => router.get(marketUrl(url, chosen))}
            />
        </div>
    );
}
