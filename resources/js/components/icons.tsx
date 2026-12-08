import type { SVGProps } from 'react';

type IconProps = SVGProps<SVGSVGElement>;

function Icon({ children, ...props }: IconProps) {
    return (
        <svg
            viewBox="0 0 24 24"
            width="1em"
            height="1em"
            fill="none"
            stroke="currentColor"
            strokeWidth={1.75}
            strokeLinecap="round"
            strokeLinejoin="round"
            aria-hidden
            focusable={false}
            {...props}
        >
            {children}
        </svg>
    );
}

export function AssetsIcon(props: IconProps) {
    return (
        <Icon {...props}>
            <path d="M12 3.5a8.5 8.5 0 1 0 8.5 8.5H12z" />
            <path d="M15 3.8A8.5 8.5 0 0 1 20.2 9H15z" />
        </Icon>
    );
}

export function CandlesIcon(props: IconProps) {
    return (
        <Icon {...props}>
            <path d="M8 3.5v3M8 17.5v3M16 6.5v3M16 15.5v2" />
            <rect x="5.5" y="6.5" width="5" height="11" rx="1.25" />
            <rect x="13.5" y="9.5" width="5" height="6" rx="1.25" />
        </Icon>
    );
}

export function StarIcon({ filled = false, ...props }: IconProps & { filled?: boolean }) {
    return (
        <Icon {...props} fill={filled ? 'currentColor' : 'none'}>
            <path d="m12 3.6 2.55 5.3 5.83.75-4.28 4.04 1.07 5.78L12 16.67l-5.17 2.8 1.07-5.78-4.28-4.04 5.83-.75z" />
        </Icon>
    );
}

export function OrdersIcon(props: IconProps) {
    return (
        <Icon {...props}>
            <rect x="4.5" y="3.5" width="15" height="17" rx="2.5" />
            <path d="M8.5 8.5h7M8.5 12h7M8.5 15.5h4" />
        </Icon>
    );
}

export function SearchIcon(props: IconProps) {
    return (
        <Icon {...props}>
            <circle cx="10.5" cy="10.5" r="6" />
            <path d="m15 15 5 5" />
        </Icon>
    );
}

export function ChevronLeftIcon(props: IconProps) {
    return (
        <Icon {...props}>
            <path d="m14.5 5-7 7 7 7" />
        </Icon>
    );
}

export function ChevronRightIcon(props: IconProps) {
    return (
        <Icon {...props}>
            <path d="m9.5 5 7 7-7 7" />
        </Icon>
    );
}

export function PlusIcon(props: IconProps) {
    return (
        <Icon {...props}>
            <path d="M12 5v14M5 12h14" />
        </Icon>
    );
}

export function MinusIcon(props: IconProps) {
    return (
        <Icon {...props}>
            <path d="M5 12h14" />
        </Icon>
    );
}

export function CloseIcon(props: IconProps) {
    return (
        <Icon {...props}>
            <path d="m6.5 6.5 11 11M17.5 6.5l-11 11" />
        </Icon>
    );
}

/** The product's mark: two candles, the first up and the second down. */
export function BrandMark({ className }: { className?: string }) {
    return (
        <svg viewBox="0 0 32 32" aria-hidden focusable={false} className={className}>
            <rect width="32" height="32" rx="9" fill="var(--color-label)" />
            <path
                d="M11.5 7v4M11.5 21v4M20.5 9.5v3M20.5 19.5v3"
                stroke="var(--color-surface)"
                strokeWidth="2"
                strokeLinecap="round"
            />
            <rect x="8.5" y="11" width="6" height="10" rx="1.5" fill="#e32729" />
            <rect x="17.5" y="12.5" width="6" height="7" rx="1.5" fill="#1d8139" />
        </svg>
    );
}
