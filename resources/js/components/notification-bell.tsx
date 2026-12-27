import { Link, router } from '@inertiajs/react';
import { Bell as BellIcon } from 'lucide-react';
import { useEffect, useRef, useState } from 'react';
import { useRelativeTime } from '@/lib/dates';
import { useT } from '@/lib/t';
import type { Bell } from '@/types/inertia';

/** Cada página trae los datos al día; entre una y otra se vuelven a pedir cada `poll_seconds`. */
export function NotificationBell({ bell }: { bell: Bell }) {
    const t = useT();
    const relativeTime = useRelativeTime();
    const container = useRef<HTMLDivElement>(null);
    const button = useRef<HTMLButtonElement>(null);
    const [open, setOpen] = useState(false);
    const [{ unread, latest }, setCurrent] = useState(bell);

    useEffect(() => {
        setCurrent(bell);

        if (bell.poll_seconds === 0) {
            return;
        }

        const abort = new AbortController();
        const timer = setInterval(async () => {
            if (document.hidden) {
                return;
            }

            try {
                const response = await fetch('/notifications/bell', {
                    headers: { accept: 'application/json' },
                    signal: abort.signal,
                });

                if (response.ok) {
                    setCurrent(await response.json());
                }
            } catch {
                // Sin red se queda lo último que se supo, y se reintenta en la siguiente vuelta...
            }
        }, bell.poll_seconds * 1000);

        return () => {
            abort.abort();
            clearInterval(timer);
        };
    }, [bell]);

    useEffect(() => {
        if (!open) {
            return;
        }

        function closeOutside({ target }: Event) {
            if (!container.current?.contains(target as Node)) {
                setOpen(false);
            }
        }

        function closeWithEscape({ key }: KeyboardEvent) {
            if (key === 'Escape') {
                setOpen(false);
                button.current?.focus();
            }
        }

        document.addEventListener('pointerdown', closeOutside);
        document.addEventListener('focusin', closeOutside);
        document.addEventListener('keydown', closeWithEscape);

        return () => {
            document.removeEventListener('pointerdown', closeOutside);
            document.removeEventListener('focusin', closeOutside);
            document.removeEventListener('keydown', closeWithEscape);
        };
    }, [open]);

    return (
        <div ref={container} className="relative">
            <button
                ref={button}
                type="button"
                aria-expanded={open}
                aria-controls="notificaciones"
                aria-label={unread > 0 ? t('Notificaciones: :count sin leer', { count: unread }) : t('Notificaciones')}
                onClick={() => setOpen(!open)}
                className="relative inline-flex size-10 cursor-pointer items-center justify-center rounded-md text-muted hover:bg-line hover:text-ink"
            >
                <BellIcon aria-hidden className="size-5" />
                {unread > 0 && (
                    <span
                        aria-hidden
                        className="absolute top-0.5 right-0.5 inline-flex h-4 min-w-4 items-center justify-center rounded-full bg-accent px-1 text-[0.625rem] font-semibold text-on-accent"
                    >
                        {unread > 9 ? '9+' : unread}
                    </span>
                )}
            </button>

            <section
                id="notificaciones"
                hidden={!open}
                aria-label={t('Notificaciones')}
                className="absolute right-0 z-30 mt-2 w-80 max-w-[calc(100vw-2rem)] overflow-hidden rounded-lg border border-line bg-surface shadow-lg"
            >
                <div className="flex min-h-11 items-center justify-between gap-2 border-b border-line px-4">
                    <p className="text-sm font-semibold">{t('Notificaciones')}</p>
                    {unread > 0 && (
                        <button
                            type="button"
                            onClick={() =>
                                router.post(
                                    '/notifications/read-all',
                                    {},
                                    { preserveScroll: true, preserveState: true },
                                )
                            }
                            className="min-h-10 cursor-pointer text-xs text-accent hover:underline"
                        >
                            {t('Marcar todas')}
                        </button>
                    )}
                </div>

                {latest.length === 0 ? (
                    <p className="px-4 py-6 text-center text-sm text-muted">{t('Sin notificaciones.')}</p>
                ) : (
                    <ul className="max-h-80 divide-y divide-line overflow-y-auto">
                        {latest.map((notice) => (
                            <li key={notice.id}>
                                <a
                                    href={notice.url ?? '/notifications'}
                                    className="flex items-start gap-3 px-4 py-3 hover:bg-line"
                                >
                                    <span className="grid min-w-0 flex-1 gap-0.5">
                                        <span className="truncate text-sm font-medium">{notice.title}</span>
                                        <span className="line-clamp-2 text-xs text-muted">{notice.body}</span>
                                        <span className="text-xs text-muted">
                                            {notice.category} · {relativeTime(notice.created_at)}
                                        </span>
                                    </span>
                                    {notice.unread && (
                                        <span className="mt-1.5 size-2 shrink-0 rounded-full bg-accent">
                                            <span className="sr-only">{t('Sin leer')}</span>
                                        </span>
                                    )}
                                </a>
                            </li>
                        ))}
                    </ul>
                )}

                <Link
                    href="/notifications"
                    className="flex min-h-11 items-center justify-center border-t border-line text-sm text-accent hover:bg-line"
                >
                    {t('Ver todas')}
                </Link>
            </section>
        </div>
    );
}
