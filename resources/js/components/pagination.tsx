import { Link } from '@inertiajs/react';
import { useT } from '@/lib/t';
import type { PageLink } from '@/types';

const item = 'inline-flex min-h-10 min-w-10 items-center justify-center rounded-md px-3 text-sm';

export function Pagination({ links }: { links: PageLink[] }) {
    const t = useT();

    if (links.length <= 3) {
        return null;
    }

    return (
        <nav aria-label={t('Paginación')} className="flex flex-wrap gap-1">
            {links.map((link, index) => {
                const label = link.label.replace(/&laquo;|&raquo;/g, '').trim();

                return link.url ? (
                    <Link
                        key={index}
                        href={link.url}
                        preserveScroll
                        aria-current={link.active ? 'page' : undefined}
                        className={`${item} ${link.active ? 'bg-accent text-on-accent' : 'hover:bg-line'}`}
                    >
                        {label}
                    </Link>
                ) : (
                    <span key={index} className={`${item} text-muted`}>
                        {label}
                    </span>
                );
            })}
        </nav>
    );
}
