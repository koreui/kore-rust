import { router, useForm } from '@inertiajs/react';
import { useId, useRef, useState } from 'react';
import { Button } from '@/components/button';
import { ConfirmDialog } from '@/components/confirm-dialog';
import { useT } from '@/lib/t';

export interface CurrentFile {
    name: string;
    size: number;
    url: string | null;
}

interface Props {
    /** `POST` sube una versión nueva en el campo `file`; `DELETE` archiva la vigente. */
    action: string;
    current: CurrentFile | null;
    label: string;
    hint?: string;
    accept?: string;
    maxKilobytes?: number;
    className?: string;
}

function readableSize(bytes: number) {
    return bytes < 1024 * 1024
        ? `${Math.max(1, Math.round(bytes / 1024))} KB`
        : `${(bytes / 1024 / 1024).toFixed(1)} MB`;
}

/** Va fuera del `<form>` de la pantalla: guardar el archivo y guardar el formulario son dos cosas. */
export function SlotUpload({ action, current, label, hint, accept, maxKilobytes, className = '' }: Props) {
    const t = useT();
    const id = useId();
    const input = useRef<HTMLInputElement>(null);
    const [confirming, setConfirming] = useState(false);
    const { data, setData, post, processing, progress, errors, setError, clearErrors, reset } = useForm<{
        file: File | null;
    }>({ file: null });

    function choose(file: File | null) {
        clearErrors();

        if (file && maxKilobytes && file.size > maxKilobytes * 1024) {
            clear();
            setError('file', t('El archivo supera el máximo de :size MB.', { size: maxKilobytes / 1024 }));

            return;
        }

        setData('file', file);
    }

    function clear() {
        reset();

        if (input.current) {
            input.current.value = '';
        }
    }

    const note = errors.file ?? hint;

    return (
        <section aria-label={label} className={`grid gap-3 ${className}`}>
            {current && (
                <div className="flex items-center gap-3 rounded-md border border-line bg-surface p-3">
                    {current.url && (
                        <img src={current.url} alt="" className="size-14 shrink-0 rounded-md object-cover" />
                    )}
                    <div className="min-w-0 flex-1 text-sm">
                        <p className="truncate font-medium">{current.name}</p>
                        <p className="text-muted">{readableSize(current.size)}</p>
                    </div>
                    <Button variant="danger" onClick={() => setConfirming(true)}>
                        {t('Quitar')}
                    </Button>
                </div>
            )}

            <div className="grid gap-1.5">
                <label htmlFor={id} className="text-sm font-medium">
                    {current ? t('Sustituir por otro archivo') : label}
                </label>
                <div className="flex flex-wrap items-center gap-3">
                    <input
                        ref={input}
                        id={id}
                        type="file"
                        accept={accept}
                        disabled={processing}
                        aria-invalid={errors.file ? true : undefined}
                        aria-describedby={note ? `${id}-note` : undefined}
                        onChange={(event) => choose(event.target.files?.[0] ?? null)}
                        className="min-w-0 flex-1 text-sm file:mr-3 file:min-h-10 file:cursor-pointer file:rounded-md file:border file:border-solid file:border-line file:bg-surface file:px-4 file:font-medium file:text-ink"
                    />
                    <Button
                        variant="secondary"
                        disabled={processing || !data.file}
                        onClick={() => post(action, { preserveScroll: true, onSuccess: clear })}
                    >
                        {t('Guardar archivo')}
                    </Button>
                </div>
                {progress && (
                    <progress aria-label={label} value={progress.percentage ?? 0} max={100} className="h-1 w-full" />
                )}
                {note && (
                    <p id={`${id}-note`} className={`text-sm ${errors.file ? 'text-danger' : 'text-muted'}`}>
                        {note}
                    </p>
                )}
            </div>

            <ConfirmDialog
                open={confirming}
                title={t('¿Quitar este archivo?')}
                description={t('Deja de mostrarse, pero se conserva en el historial.')}
                confirmLabel={t('Quitar')}
                onConfirm={() => router.delete(action, { preserveScroll: true })}
                onClose={() => setConfirming(false)}
            />
        </section>
    );
}
