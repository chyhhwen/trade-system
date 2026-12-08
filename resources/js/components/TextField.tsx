import { type InputHTMLAttributes, type ReactNode, useId } from 'react';

interface Props extends InputHTMLAttributes<HTMLInputElement> {
    label: string;
    error?: string;
    /** Controls inside the field, before and after the text, such as a stepper's buttons. */
    before?: ReactNode;
    after?: ReactNode;
}

export default function TextField({ label, error, before, after, ...input }: Props) {
    const id = useId();

    return (
        <div className="flex flex-col gap-1.5">
            <label htmlFor={id} className="text-[0.8125rem] font-medium text-secondary">
                {label}
            </label>
            <div className="flex h-11 items-center rounded-xl bg-fill transition-shadow focus-within:ring-2 focus-within:ring-accent has-[[aria-invalid]]:ring-2 has-[[aria-invalid]]:ring-danger">
                {before}
                <input
                    {...input}
                    id={id}
                    aria-invalid={error ? true : undefined}
                    aria-describedby={error ? `${id}-error` : undefined}
                    className="h-full w-full min-w-0 bg-transparent px-3.5 text-[0.9375rem] text-label tabular-nums outline-none placeholder:text-secondary"
                />
                {after}
            </div>
            {error && (
                <p id={`${id}-error`} className="text-[0.8125rem] text-danger">
                    {error}
                </p>
            )}
        </div>
    );
}
