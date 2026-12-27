import { router } from '@inertiajs/react';
import { Search } from 'lucide-react';
import { useEffect, useRef, useState } from 'react';
import type { NavigationItem } from '@/lib/navigation';
import { useT } from '@/lib/t';

export function Spotlight({ items }: { items: NavigationItem[] }) {
    const t = useT();
    const dialog = useRef<HTMLDialogElement>(null);
    const [query, setQuery] = useState('');
    const [selected, setSelected] = useState(0);
    const matches = items.filter(({ label }) => t(label).toLowerCase().includes(query.trim().toLowerCase()));

    useEffect(() => {
        function open(event: KeyboardEvent) {
            if ((event.metaKey || event.ctrlKey) && event.key.toLowerCase() === 'k') {
                event.preventDefault();
                dialog.current?.showModal();
            }
        }

        document.addEventListener('keydown', open);

        return () => document.removeEventListener('keydown', open);
    }, []);

    function visit(item: NavigationItem | undefined) {
        if (item) {
            dialog.current?.close();
            router.visit(item.href);
        }
    }

    return (
        <>
            <button
                type="button"
                onClick={() => dialog.current?.showModal()}
                className="flex min-h-10 w-full max-w-72 cursor-pointer items-center gap-2 rounded-md border border-line bg-surface px-3 text-sm text-muted hover:border-muted"
            >
                <Search aria-hidden className="size-4" />
                <span className="flex-1 text-left">{t('Buscar...')}</span>
                <kbd className="hidden font-sans text-xs sm:inline">⌘K</kbd>
            </button>

            <dialog
                ref={dialog}
                aria-label={t('Buscar...')}
                onClose={() => {
                    setQuery('');
                    setSelected(0);
                }}
                className="mx-auto mt-[15vh] w-full max-w-lg rounded-lg border border-line bg-surface p-2 text-ink backdrop:bg-black/50"
            >
                <input
                    aria-label={t('Buscar...')}
                    placeholder={t('Buscar...')}
                    value={query}
                    onChange={(event) => {
                        setQuery(event.target.value);
                        setSelected(0);
                    }}
                    onKeyDown={(event) => {
                        if (event.key === 'ArrowDown' || event.key === 'ArrowUp') {
                            event.preventDefault();
                            const step = event.key === 'ArrowDown' ? 1 : -1;
                            setSelected((selected + step + matches.length) % Math.max(matches.length, 1));
                        }
                        if (event.key === 'Enter') {
                            visit(matches[selected]);
                        }
                    }}
                    className="min-h-11 w-full bg-transparent px-3 text-sm outline-none"
                />
                <ul className="border-t border-line pt-2">
                    {matches.map((item, index) => (
                        <li key={item.href}>
                            <button
                                type="button"
                                onClick={() => visit(item)}
                                className={`flex min-h-10 w-full cursor-pointer items-center gap-3 rounded-md px-3 text-left text-sm hover:bg-line ${index === selected ? 'bg-line' : ''}`}
                            >
                                <item.icon aria-hidden className="size-4 text-muted" />
                                {t(item.label)}
                            </button>
                        </li>
                    ))}
                    {matches.length === 0 && (
                        <li className="px-3 py-4 text-sm text-muted">{t('No hay resultados.')}</li>
                    )}
                </ul>
            </dialog>
        </>
    );
}
