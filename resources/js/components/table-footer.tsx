import { router } from '@inertiajs/react';
import { useId } from 'react';
import { Pagination } from '@/components/pagination';
import { useT } from '@/lib/t';
import type { Paginated } from '@/types';

/** Las de `core::tables`. */
const pageSizes = [10, 25, 50, 100];

export function TableFooter({ page }: { page: Paginated<unknown> }) {
    const t = useT();
    const id = useId();

    if (page.total === 0) {
        return null;
    }

    function resize(rows: string) {
        const url = new URL(window.location.href);
        url.searchParams.set('per_page', rows);
        url.searchParams.delete('page');
        router.get(url.pathname + url.search, {}, { preserveScroll: true, preserveState: true });
    }

    return (
        <div className="flex flex-wrap items-center justify-between gap-4 text-sm text-muted">
            <p>
                {t('Mostrando :from a :to de :total resultados', {
                    from: page.from ?? 0,
                    to: page.to ?? 0,
                    total: page.total,
                })}
            </p>

            <div className="flex items-center gap-2">
                <label htmlFor={id}>{t('Por página')}</label>
                <select
                    id={id}
                    value={page.per_page}
                    onChange={({ target }) => resize(target.value)}
                    className="min-h-10 rounded-md border border-line bg-surface px-2 text-ink"
                >
                    {pageSizes.map((rows) => (
                        <option key={rows} value={rows}>
                            {rows}
                        </option>
                    ))}
                </select>
            </div>

            <Pagination links={page.links} />
        </div>
    );
}
