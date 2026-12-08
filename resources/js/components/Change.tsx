import { formatPercent } from '../format';

interface Props {
    value: number;
    format: (value: number) => string;
    /** The same change as a percentage, shown after it. */
    percent?: number;
    /** A filled capsule, as in lists, rather than colored text. */
    pill?: boolean;
}

/** Red is up and green is down, as on Taiwanese quote boards. The arrow says the same without color. */
export default function Change({ value, format, percent, pill = false }: Props) {
    const direction = value > 0 ? 'up' : value < 0 ? 'down' : 'flat';
    const amount = direction === 'flat' ? format(0) : `${direction === 'up' ? '▲' : '▼'} ${format(Math.abs(value))}`;
    const text =
        percent === undefined || !Number.isFinite(percent) ? amount : `${amount} (${formatPercent(Math.abs(percent))})`;

    if (pill) {
        const fills = { up: 'bg-up-fill text-white', down: 'bg-down-fill text-white', flat: 'bg-fill text-label' };

        return (
            <span
                className={`inline-flex min-w-[5.25rem] justify-end rounded-lg px-2 py-1 text-[0.8125rem] font-semibold tabular-nums ${fills[direction]}`}
            >
                {text}
            </span>
        );
    }

    const inks = { up: 'text-up', down: 'text-down', flat: 'text-secondary' };

    return <span className={`tabular-nums ${inks[direction]}`}>{text}</span>;
}
