import { Link, router, usePage } from '@inertiajs/react';
import { Badge } from '@/components/badge';
import { Button, buttonClass } from '@/components/button';
import { EmptyState } from '@/components/empty-state';
import { SelectField, Toggle } from '@/components/field';
import { Pagination } from '@/components/pagination';
import { AppLayout } from '@/layouts/app-layout';
import { useRelativeTime } from '@/lib/dates';
import { useT } from '@/lib/t';
import type { Choice, Paginated } from '@/types';
import type { NotificationCategory } from '@/types/generated/NotificationCategory';
import type { Notice } from '@/types/inertia';

interface Filters {
    category: NotificationCategory | null;
    unread: boolean;
}

interface Props {
    notifications: Paginated<Notice>;
    filters: Filters;
    categories: Choice<NotificationCategory>[];
}

export default function Index({ notifications, filters, categories }: Props) {
    const t = useT();
    const relativeTime = useRelativeTime();
    const { bell } = usePage().props;

    function filter({ category, unread }: Filters) {
        router.get(
            '/notifications',
            { ...(category ? { category } : {}), ...(unread ? { unread: '1' } : {}) },
            { preserveState: true, preserveScroll: true, replace: true },
        );
    }

    return (
        <AppLayout
            title={t('Notificaciones')}
            actions={
                <Link href="/notifications/preferences" className={buttonClass('secondary')}>
                    {t('Preferencias')}
                </Link>
            }
        >
            <div className="flex flex-wrap items-end justify-between gap-4">
                <div className="flex flex-wrap items-end gap-4">
                    <SelectField
                        label={t('Categoría')}
                        value={filters.category ?? ''}
                        onChange={({ target }) =>
                            filter({ ...filters, category: (target.value || null) as Filters['category'] })
                        }
                    >
                        <option value="">{t('Todas las categorías')}</option>
                        {categories.map(({ value, label }) => (
                            <option key={value} value={value}>
                                {t(label)}
                            </option>
                        ))}
                    </SelectField>
                    <div className="flex min-h-10 items-center gap-2 text-sm">
                        <Toggle
                            label={t('Sólo sin leer')}
                            checked={filters.unread}
                            onChange={(unread) => filter({ ...filters, unread })}
                        />
                        <span aria-hidden>{t('Sólo sin leer')}</span>
                    </div>
                </div>
                {bell !== null && bell.unread > 0 && (
                    <Button
                        variant="secondary"
                        onClick={() => router.post('/notifications/read-all', {}, { preserveScroll: true })}
                    >
                        {t('Marcar todas como leídas')}
                    </Button>
                )}
            </div>

            {notifications.data.length === 0 ? (
                <EmptyState title={t('Sin notificaciones')}>
                    {filters.unread || filters.category
                        ? t('No hay notificaciones con estos filtros.')
                        : t('Todavía no tienes notificaciones.')}
                </EmptyState>
            ) : (
                <ul className="grid gap-2">
                    {notifications.data.map((notice) => (
                        <li
                            key={notice.id}
                            className={`flex flex-wrap items-start justify-between gap-3 rounded-lg border bg-surface p-4 ${notice.unread ? 'border-accent' : 'border-line'}`}
                        >
                            <div className="grid min-w-0 flex-1 basis-60 gap-1">
                                <div className="flex flex-wrap items-center gap-2">
                                    <h2 className="font-medium break-words">{notice.title}</h2>
                                    <Badge>{notice.category}</Badge>
                                    {notice.unread && <Badge color="accent">{t('Sin leer')}</Badge>}
                                </div>
                                <p className="text-sm break-words text-muted">{notice.body}</p>
                                <time dateTime={notice.created_at} className="text-xs text-muted">
                                    {relativeTime(notice.created_at)}
                                </time>
                            </div>
                            <div className="flex flex-wrap gap-2">
                                {notice.url && (
                                    <a href={notice.url} className={buttonClass('secondary')}>
                                        {t('Abrir')}
                                    </a>
                                )}
                                {notice.unread && (
                                    <Button
                                        variant="secondary"
                                        onClick={() =>
                                            router.post(
                                                `/notifications/${notice.id}/read`,
                                                {},
                                                { preserveScroll: true },
                                            )
                                        }
                                    >
                                        {t('Marcar leída')}
                                    </Button>
                                )}
                            </div>
                        </li>
                    ))}
                </ul>
            )}

            <Pagination links={notifications.links} />
        </AppLayout>
    );
}
