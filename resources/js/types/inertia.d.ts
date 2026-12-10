import '@inertiajs/core';

import type { OrderPreview } from './models';

export interface User {
    id: number;
    name: string;
    email: string;
}

declare module '@inertiajs/core' {
    export interface InertiaConfig {
        sharedPageProps: {
            name: string;
            status: string | null;
            auth: { user: User | null };
            /** Whether orders match against live quotes during the session, rather than the day's prices after it. */
            live: boolean;
            /** Whether US stocks trade, with prices from Massive. */
            usMarket: boolean;
        };
        flashDataType: {
            toast?: string;
            preview?: OrderPreview;
        };
    }
}
