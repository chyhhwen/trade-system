interface Props {
    value: number;
    format: (value: number) => string;
}

/** Red is up and green is down, as on Taiwanese quote boards. */
export default function Change({ value, format }: Props) {
    if (value === 0) {
        return <span className="text-zinc-600">{format(0)}</span>;
    }

    return (
        <span className={value > 0 ? 'text-red-700' : 'text-green-700'}>
            {value > 0 ? '▲' : '▼'} {format(Math.abs(value))}
        </span>
    );
}
