import type { ComponentProps } from 'react';

const variants = {
    primary: 'bg-accent text-on-accent hover:opacity-90',
    secondary: 'border border-line bg-surface hover:border-muted',
    danger: 'text-danger hover:underline',
};

const base =
    'inline-flex min-h-10 cursor-pointer items-center justify-center rounded-md px-4 text-sm font-medium disabled:cursor-default disabled:opacity-60';

export function buttonClass(variant: keyof typeof variants = 'primary') {
    return `${base} ${variants[variant]}`;
}

interface Props extends ComponentProps<'button'> {
    variant?: keyof typeof variants;
}

export function Button({ variant = 'primary', type = 'button', ...props }: Props) {
    return <button type={type} className={buttonClass(variant)} {...props} />;
}
