import type { ReactNode } from 'react';

import { type ButtonTone, buttonClass } from '../ui';

interface Props {
    processing: boolean;
    tone?: ButtonTone;
    block?: boolean;
    children: ReactNode;
}

export default function SubmitButton({ processing, tone, block = true, children }: Props) {
    return (
        <button type="submit" disabled={processing} aria-busy={processing} className={buttonClass({ tone, block })}>
            {children}
        </button>
    );
}
