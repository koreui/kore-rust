import { Link } from '@inertiajs/react';
import { ArrowDown, ArrowUp } from 'lucide-react';

interface Props {
    href: string;
    label: string;
    sort: string;
    current: string;
    ascending: boolean;
    /** Los filtros activos, para no perderlos al reordenar. */
    query: Record<string, string | null | undefined>;
}

export function SortableHeader({ href, label, sort, current, ascending, query }: Props) {
    const active = current === sort;
    const Icon = ascending ? ArrowUp : ArrowDown;

    return (
        <th
            scope="col"
            aria-sort={active ? (ascending ? 'ascending' : 'descending') : undefined}
            className="px-4 py-3 font-medium"
        >
            <Link
                href={href}
                data={{
                    ...Object.fromEntries(Object.entries(query).filter(([, value]) => value)),
                    sort,
                    ascending: String(active && !ascending),
                }}
                preserveScroll
                className="inline-flex items-center gap-1 whitespace-nowrap hover:text-ink"
            >
                {label}
                {active && <Icon aria-hidden className="size-3.5" />}
            </Link>
        </th>
    );
}
