import type { ReactNode } from 'react';

export interface Segment<T extends string> {
    value: T;
    label: ReactNode;
    /** Fills the selected segment with the side's color, as buy and sell buttons are on Taiwanese apps. */
    tone?: 'buy' | 'sell';
}

interface Props<T extends string> {
    /** Names the group for assistive technology. */
    label: string;
    /** The radio group's name, which a form submits. */
    name: string;
    segments: Segment<T>[];
    value: T;
    onChange: (value: T) => void;
    size?: 'sm' | 'md';
}

const thumbs = { buy: 'bg-up-fill', sell: 'bg-down-fill' };

/** Radio buttons drawn as one control, with a thumb that slides to the chosen segment. */
export default function SegmentedControl<T extends string>({
    label,
    name,
    segments,
    value,
    onChange,
    size = 'md',
}: Props<T>) {
    const index = Math.max(
        0,
        segments.findIndex((segment) => segment.value === value),
    );
    const tone = segments[index]?.tone;

    return (
        <div
            role="radiogroup"
            aria-label={label}
            className={`relative grid rounded-full bg-fill p-0.5 ${size === 'sm' ? 'h-8' : 'h-10'}`}
            style={{ gridTemplateColumns: `repeat(${segments.length}, minmax(0, 1fr))` }}
        >
            <span
                aria-hidden
                className={`absolute inset-y-0.5 left-0.5 rounded-full shadow-[0_1px_3px_rgb(0_0_0/0.12)] transition-[translate,background-color] duration-300 ease-spring motion-reduce:transition-none ${tone ? thumbs[tone] : 'bg-surface dark:bg-[#636366]'}`}
                style={{
                    width: `calc((100% - 0.25rem) / ${segments.length})`,
                    translate: `${index * 100}% 0`,
                }}
            />
            {segments.map((segment) => {
                const selected = segment.value === value;

                return (
                    <label
                        key={segment.value}
                        className={`relative flex cursor-pointer items-center justify-center rounded-full px-2 font-semibold whitespace-nowrap transition-colors select-none active:opacity-60 has-[:focus-visible]:outline-2 has-[:focus-visible]:outline-accent ${size === 'sm' ? 'text-[0.8125rem]' : 'text-[0.9375rem]'} ${selected ? (segment.tone ? 'text-white' : 'text-label') : 'text-secondary hover:text-label'}`}
                    >
                        <input
                            type="radio"
                            name={name}
                            value={segment.value}
                            checked={selected}
                            onChange={() => onChange(segment.value)}
                            className="sr-only"
                        />
                        {segment.label}
                    </label>
                );
            })}
        </div>
    );
}
