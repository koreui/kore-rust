import { Form, Link, router } from '@inertiajs/react';
import { useState } from 'react';
import { Badge } from '@/components/badge';
import { Button, buttonClass } from '@/components/button';
import { ColumnPicker, useColumns } from '@/components/column-picker';
import { ConfirmDialog } from '@/components/confirm-dialog';
import { EmptyState } from '@/components/empty-state';
import { SelectField, TextField } from '@/components/field';
import { SortableHeader } from '@/components/sortable-header';
import { TableFooter } from '@/components/table-footer';
import { AppLayout } from '@/layouts/app-layout';
import { useDateTime } from '@/lib/dates';
import { useT } from '@/lib/t';
import type { Paginated } from '@/types';

interface EndpointRow {
    uuid: string;
    name: string;
    url: string;
    all_events: boolean;
    events: number;
    active: boolean;
    open_deliveries: number;
    created_at: string;
}

type Sort = 'name' | 'open' | 'created_at';

interface Filters {
    search: string | null;
    active: boolean | null;
    sort: Sort | null;
    ascending: boolean;
}

interface Props {
    endpoints: Paginated<EndpointRow>;
    filters: Filters;
}

export default function Index({ endpoints, filters }: Props) {
    const t = useT();
    const dateTime = useDateTime();
    const [deleting, setDeleting] = useState<EndpointRow | null>(null);
    const { shown, toggle } = useColumns<'events' | 'state' | 'open' | 'created_at'>('webhooks');
    const sorting = {
        href: '/webhooks',
        current: filters.sort ?? 'created_at',
        ascending: filters.ascending,
        query: { search: filters.search, active: filters.active?.toString(), per_page: String(endpoints.per_page) },
    };

    return (
        <AppLayout
            title={t('Webhooks')}
            actions={
                <Link href="/webhooks/create" className={buttonClass()}>
                    {t('Crear endpoint')}
                </Link>
            }
        >
            <Form
                action="/webhooks"
                method="get"
                options={{ preserveState: true }}
                className="grid items-end gap-4 sm:grid-cols-[1fr_12rem_auto]"
            >
                <input type="hidden" name="per_page" value={endpoints.per_page} />
                <TextField label={t('Buscar por nombre o URL')} name="search" defaultValue={filters.search ?? ''} />
                <SelectField label={t('Estado')} name="active" defaultValue={filters.active?.toString() ?? ''}>
                    <option value="">{t('Todos')}</option>
                    <option value="true">{t('Activo')}</option>
                    <option value="false">{t('Inactivo')}</option>
                </SelectField>
                <Button type="submit" variant="secondary">
                    {t('Filtrar')}
                </Button>
            </Form>

            <ColumnPicker
                columns={[
                    { column: 'events', label: t('Eventos') },
                    { column: 'state', label: t('Estado') },
                    { column: 'open', label: t('En cola') },
                    { column: 'created_at', label: t('Creado') },
                ]}
                shown={shown}
                toggle={toggle}
            />

            {endpoints.data.length === 0 ? (
                <EmptyState title={t('Ningún endpoint')}>
                    {t('Da de alta uno para avisar a otro sistema de lo que ocurre aquí.')}
                </EmptyState>
            ) : (
                <div className="relative overflow-x-auto rounded-md border border-line bg-surface">
                    <table className="w-full text-left text-sm">
                        <thead className="border-b border-line text-muted">
                            <tr>
                                <SortableHeader sort="name" label={t('Nombre')} {...sorting} />
                                {shown('events') && (
                                    <th scope="col" className="px-4 py-3 font-medium">
                                        {t('Eventos')}
                                    </th>
                                )}
                                {shown('state') && (
                                    <th scope="col" className="px-4 py-3 font-medium">
                                        {t('Estado')}
                                    </th>
                                )}
                                {shown('open') && <SortableHeader sort="open" label={t('En cola')} {...sorting} />}
                                {shown('created_at') && (
                                    <SortableHeader sort="created_at" label={t('Creado')} {...sorting} />
                                )}
                                <th scope="col" className="px-4 py-3">
                                    <span className="sr-only">{t('Acciones')}</span>
                                </th>
                            </tr>
                        </thead>
                        <tbody className="divide-y divide-line">
                            {endpoints.data.map((endpoint) => (
                                <tr key={endpoint.uuid}>
                                    <td className="max-w-xs px-4 py-2">
                                        <Link
                                            href={`/webhooks/${endpoint.uuid}`}
                                            className="block font-medium hover:underline"
                                        >
                                            {endpoint.name}
                                        </Link>
                                        <span className="block truncate text-muted">{endpoint.url}</span>
                                    </td>
                                    {shown('events') && (
                                        <td className="px-4 py-2">
                                            {endpoint.all_events ? t('Todos') : endpoint.events}
                                        </td>
                                    )}
                                    {shown('state') && (
                                        <td className="px-4 py-2">
                                            <Badge color={endpoint.active ? 'success' : 'neutral'}>
                                                {endpoint.active ? t('Activo') : t('Inactivo')}
                                            </Badge>
                                        </td>
                                    )}
                                    {shown('open') && <td className="px-4 py-2">{endpoint.open_deliveries}</td>}
                                    {shown('created_at') && (
                                        <td className="px-4 py-2 whitespace-nowrap">{dateTime(endpoint.created_at)}</td>
                                    )}
                                    <td className="px-4 py-2">
                                        <div className="flex items-center justify-end gap-2">
                                            <Link
                                                href={`/webhooks/${endpoint.uuid}/edit`}
                                                className={buttonClass('secondary')}
                                            >
                                                {t('Editar')}
                                            </Link>
                                            <Button
                                                variant="danger"
                                                aria-label={t('Eliminar :name', { name: endpoint.name })}
                                                onClick={() => setDeleting(endpoint)}
                                            >
                                                {t('Eliminar')}
                                            </Button>
                                        </div>
                                    </td>
                                </tr>
                            ))}
                        </tbody>
                    </table>
                </div>
            )}

            <TableFooter page={endpoints} />

            <ConfirmDialog
                open={deleting !== null}
                title={t('¿Eliminar este endpoint y todas sus entregas?')}
                description={deleting?.name}
                confirmLabel={t('Eliminar')}
                onConfirm={() => deleting && router.delete(`/webhooks/${deleting.uuid}`, { preserveScroll: true })}
                onClose={() => setDeleting(null)}
            />
        </AppLayout>
    );
}
