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
        };
        flashDataType: {
            toast?: string;
            preview?: OrderPreview;
        };
    }
}
