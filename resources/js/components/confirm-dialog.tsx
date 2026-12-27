import { useEffect, useRef } from 'react';
import { Button } from '@/components/button';
import { useT } from '@/lib/t';

interface Props {
    open: boolean;
    title: string;
    description?: string;
    confirmLabel: string;
    onConfirm: () => void;
    onClose: () => void;
}

export function ConfirmDialog({ open, title, description, confirmLabel, onConfirm, onClose }: Props) {
    const t = useT();
    const dialog = useRef<HTMLDialogElement>(null);

    useEffect(() => {
        if (open) {
            dialog.current?.showModal();
        } else {
            dialog.current?.close();
        }
    }, [open]);

    return (
        <dialog
            ref={dialog}
            onClose={onClose}
            aria-label={title}
            className="m-auto w-full max-w-md rounded-lg border border-line bg-surface p-5 text-ink backdrop:bg-black/50"
        >
            <h2 className="font-semibold">{title}</h2>
            {description && <p className="mt-2 text-sm text-muted">{description}</p>}
            <div className="mt-5 flex justify-end gap-3">
                <Button variant="secondary" onClick={onClose}>
                    {t('Cancelar')}
                </Button>
                <Button
                    variant="danger"
                    onClick={() => {
                        onConfirm();
                        onClose();
                    }}
                >
                    {confirmLabel}
                </Button>
            </div>
        </dialog>
    );
}
