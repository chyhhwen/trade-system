const tones = {
    accent: 'bg-accent-fill text-white hover:brightness-110',
    buy: 'bg-up-fill text-white hover:brightness-110',
    sell: 'bg-down-fill text-white hover:brightness-110',
    tinted: 'bg-fill text-label hover:bg-fill-strong',
    destructive: 'bg-fill text-danger hover:bg-fill-strong',
    plain: 'text-accent hover:bg-fill',
};

const sizes = {
    md: 'h-11 px-5 text-[0.9375rem]',
    sm: 'h-9 px-4 text-sm',
    xs: 'h-8 px-3 text-[0.8125rem]',
};

export type ButtonTone = keyof typeof tones;

/** Class names for a button, or a link that looks like one. */
export function buttonClass({
    tone = 'accent',
    size = 'md',
    block = false,
}: { tone?: ButtonTone; size?: keyof typeof sizes; block?: boolean } = {}) {
    return [
        'pressable inline-flex cursor-pointer select-none items-center justify-center gap-1.5 rounded-full font-semibold whitespace-nowrap disabled:cursor-not-allowed disabled:opacity-40',
        tones[tone],
        sizes[size],
        block ? 'w-full' : '',
    ].join(' ');
}

/** Class names for a table's head and body cells, which keep figures in aligned columns. */
export const table = {
    head: 'border-b border-separator text-left text-xs font-medium text-secondary',
    th: 'px-3 py-2.5 font-medium first:pl-4 last:pr-4 sm:px-4 sm:first:pl-5 sm:last:pr-5',
    row: 'border-b border-separator last:border-0',
    td: 'px-3 py-3 first:pl-4 last:pr-4 sm:px-4 sm:first:pl-5 sm:last:pr-5',
    /** A stock's name, which wraps on a phone so the figures beside it stay in view. */
    name: 'min-w-[6.5rem] whitespace-normal',
};
