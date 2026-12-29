const variants = {
    primary: 'bg-accent text-on-accent hover:opacity-90',
    secondary: 'border border-line bg-surface hover:border-muted',
    danger: 'text-danger hover:underline',
};

export type ButtonVariant = keyof typeof variants;

const base =
    'inline-flex min-h-10 cursor-pointer items-center justify-center rounded-md px-4 text-sm font-medium disabled:cursor-default disabled:opacity-60';

/** Para un enlace que se ve como un botón; los botones usan `Button`. */
export function buttonClass(variant: ButtonVariant = 'primary') {
    return `${base} ${variants[variant]}`;
}
