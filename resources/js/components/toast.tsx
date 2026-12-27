import { usePage } from '@inertiajs/react';
import { X } from 'lucide-react';
import { useEffect, useState } from 'react';
import { useT } from '@/lib/t';

/** Pinta `inertia::flash("toast", …)` y `inertia::flash("error", …)`. */
export function Toast() {
    const t = useT();
    const { flash } = usePage();
    const [visible, setVisible] = useState(true);
    const message = flash.error ?? flash.toast;

    useEffect(() => {
        setVisible(true);

        if (!flash.toast || flash.error) {
            return;
        }

        const timer = setTimeout(() => setVisible(false), 5000);

        return () => clearTimeout(timer);
    }, [flash]);

    if (!message || !visible) {
        return null;
    }

    return (
        <div
            role={flash.error ? 'alert' : 'status'}
            className="fixed right-4 bottom-4 left-4 z-50 flex items-center gap-3 rounded-md border border-line bg-surface px-4 py-3 text-sm shadow-lg sm:left-auto sm:max-w-sm"
        >
            <p className={flash.error ? 'text-danger' : ''}>{message}</p>
            <button
                type="button"
                aria-label={t('Cerrar aviso')}
                onClick={() => setVisible(false)}
                className="ml-auto cursor-pointer text-muted hover:text-ink"
            >
                <X aria-hidden className="size-4" />
            </button>
        </div>
    );
}
