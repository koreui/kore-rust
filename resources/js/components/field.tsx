import { Eye, EyeOff } from 'lucide-react';
import { useId, useState, type ComponentProps, type ReactNode } from 'react';
import { useT } from '@/lib/t';

const control = 'min-h-10 w-full rounded-md border bg-surface px-3 text-sm';

interface FieldProps {
    label: string;
    error?: string;
    hint?: string;
}

interface WrapperProps extends FieldProps {
    id: string;
    children: ReactNode;
}

function Wrapper({ id, label, error, hint, children }: WrapperProps) {
    return (
        <div className="grid gap-1.5">
            <label htmlFor={id} className="text-sm font-medium">
                {label}
            </label>
            {children}
            {(error ?? hint) && (
                <p id={`${id}-note`} className={`text-sm ${error ? 'text-danger' : 'text-muted'}`}>
                    {error ?? hint}
                </p>
            )}
        </div>
    );
}

function describe(id: string, { error, hint }: FieldProps) {
    return {
        id,
        'aria-invalid': error ? true : undefined,
        'aria-describedby': (error ?? hint) ? `${id}-note` : undefined,
        className: `${control} ${error ? 'border-danger' : 'border-line'}`,
    };
}

export function TextField({ label, error, hint, ...props }: FieldProps & ComponentProps<'input'>) {
    const id = useId();

    return (
        <Wrapper id={id} label={label} error={error} hint={hint}>
            <input {...describe(id, { label, error, hint })} {...props} />
        </Wrapper>
    );
}

export function SelectField({ label, error, hint, ...props }: FieldProps & ComponentProps<'select'>) {
    const id = useId();

    return (
        <Wrapper id={id} label={label} error={error} hint={hint}>
            <select {...describe(id, { label, error, hint })} {...props} />
        </Wrapper>
    );
}

export function TextareaField({ label, error, hint, ...props }: FieldProps & ComponentProps<'textarea'>) {
    const id = useId();

    return (
        <Wrapper id={id} label={label} error={error} hint={hint}>
            <textarea rows={4} {...describe(id, { label, error, hint })} {...props} />
        </Wrapper>
    );
}

export function PasswordField({ label, error, hint, ...props }: FieldProps & ComponentProps<'input'>) {
    const id = useId();
    const t = useT();
    const [visible, setVisible] = useState(false);

    return (
        <Wrapper id={id} label={label} error={error} hint={hint}>
            <div className="relative">
                <input {...describe(id, { label, error, hint })} {...props} type={visible ? 'text' : 'password'} />
                <button
                    type="button"
                    aria-label={visible ? t('Ocultar') : t('Mostrar')}
                    onClick={() => setVisible(!visible)}
                    className="absolute inset-y-0 right-0 inline-flex w-10 cursor-pointer items-center justify-center text-muted hover:text-ink"
                >
                    {visible ? <EyeOff aria-hidden className="size-4" /> : <Eye aria-hidden className="size-4" />}
                </button>
            </div>
        </Wrapper>
    );
}

export function CheckboxField({ label, error, hint, ...props }: FieldProps & ComponentProps<'input'>) {
    const id = useId();

    return (
        <div>
            <label className="flex min-h-10 items-center gap-2 text-sm">
                <input
                    type="checkbox"
                    className="size-4 accent-accent"
                    aria-describedby={(error ?? hint) ? `${id}-note` : undefined}
                    {...props}
                />
                {label}
            </label>
            {(error ?? hint) && (
                <p id={`${id}-note`} className={`text-sm ${error ? 'text-danger' : 'text-muted'}`}>
                    {error ?? hint}
                </p>
            )}
        </div>
    );
}

interface ToggleProps {
    label: string;
    checked: boolean;
    disabled?: boolean;
    onChange: (checked: boolean) => void;
}

export function Toggle({ label, checked, disabled, onChange }: ToggleProps) {
    return (
        <button
            type="button"
            role="switch"
            aria-checked={checked}
            aria-label={label}
            disabled={disabled}
            onClick={() => onChange(!checked)}
            className="inline-flex h-6 w-11 shrink-0 cursor-pointer items-center rounded-full border border-line bg-line p-0.5 disabled:cursor-default disabled:opacity-60 aria-checked:border-accent aria-checked:bg-accent"
        >
            <span
                className={`size-4.5 rounded-full bg-surface transition-transform ${checked ? 'translate-x-5' : ''}`}
            />
        </button>
    );
}
