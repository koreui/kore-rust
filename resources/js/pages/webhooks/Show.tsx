import { Link, router } from '@inertiajs/react';
import { type ComponentProps, Fragment, useState } from 'react';
import { Alert } from '@/components/alert';
import { Badge } from '@/components/badge';
import { Button, buttonClass } from '@/components/button';
import { Card } from '@/components/card';
import { ConfirmDialog } from '@/components/confirm-dialog';
import { CopyButton } from '@/components/copy-button';
import { EmptyState } from '@/components/empty-state';
import { SelectField } from '@/components/field';
import { AppLayout } from '@/layouts/app-layout';
import { useDateTime } from '@/lib/dates';
import { useT } from '@/lib/t';
import type { Choice } from '@/types';

type DeliveryStatus = 'pending' | 'failed' | 'delivered' | 'exhausted';

interface Delivery {
    uuid: string;
    event: string;
    status: DeliveryStatus;
    status_label: string;
    retryable: boolean;
    attempts: number;
    response_status: number | null;
    last_error: string | null;
    payload: unknown;
    created_at: string;
    next_attempt_at: string | null;
}

interface Props {
    endpoint: {
        uuid: string;
        name: string;
        url: string;
        subscribed_events: string[];
        active: boolean;
        created_at: string;
    };
    secret: string | null;
    summary: { status: DeliveryStatus; label: string; count: number }[];
    deliveries: Delivery[];
    statuses: Choice<DeliveryStatus>[];
    filters: { status: DeliveryStatus | null };
}

const colors: Record<DeliveryStatus, ComponentProps<typeof Badge>['color']> = {
    pending: 'neutral',
    failed: 'warning',
    delivered: 'success',
    exhausted: 'danger',
};

export default function Show({ endpoint, secret, summary, deliveries, statuses, filters }: Props) {
    const t = useT();
    const dateTime = useDateTime();
    const [rotating, setRotating] = useState(false);
    const path = `/webhooks/${endpoint.uuid}`;
    const events = endpoint.subscribed_events.includes('*') ? [t('Todos los eventos')] : endpoint.subscribed_events;

    return (
        <AppLayout
            title={endpoint.name}
            actions={
                <div className="flex flex-wrap gap-2">
                    <Link href="/webhooks" className={buttonClass('secondary')}>
                        {t('Volver al listado')}
                    </Link>
                    <Link href={`${path}/edit`} className={buttonClass('secondary')}>
                        {t('Editar')}
                    </Link>
                    <Button variant="danger" onClick={() => setRotating(true)}>
                        {t('Rotar secreto')}
                    </Button>
                </div>
            }
        >
            {secret && (
                <Card title={t('Secreto de firma')}>
                    <Alert type="warning" title={t('Cópialo ahora')}>
                        {t(
                            'No se vuelve a mostrar. Es la clave con la que el receptor verifica la cabecera X-Kore-Signature.',
                        )}
                    </Alert>
                    <div className="flex flex-wrap items-center gap-3">
                        <code className="min-w-0 text-sm break-all">{secret}</code>
                        <CopyButton value={secret} />
                    </div>
                </Card>
            )}

            <Card>
                <div className="flex flex-wrap gap-2">
                    <Badge color={endpoint.active ? 'success' : 'neutral'}>
                        {endpoint.active ? t('Activo') : t('Inactivo')}
                    </Badge>
                    {events.map((event) => (
                        <Badge key={event} color="accent">
                            {event}
                        </Badge>
                    ))}
                </div>
                <dl className="grid gap-3 text-sm sm:grid-cols-2">
                    <div className="sm:col-span-2">
                        <dt className="text-muted">{t('URL de destino')}</dt>
                        <dd className="break-all">{endpoint.url}</dd>
                    </div>
                    <div>
                        <dt className="text-muted">{t('Identificador público')}</dt>
                        <dd className="font-mono break-all">{endpoint.uuid}</dd>
                    </div>
                    <div>
                        <dt className="text-muted">{t('Creado')}</dt>
                        <dd>{dateTime(endpoint.created_at)}</dd>
                    </div>
                </dl>
                <div className="flex flex-wrap gap-2">
                    {summary.map(({ status, label, count }) => (
                        <Badge key={status} color={colors[status]}>
                            {t(label)}: {count}
                        </Badge>
                    ))}
                </div>
            </Card>

            <Card
                title={t('Últimas entregas')}
                description={t('Las 50 más recientes. Lo que ya no está aquí se lo llevó webhooks:prune.')}
                actions={
                    <SelectField
                        label={t('Estado')}
                        value={filters.status ?? ''}
                        onChange={({ target }) =>
                            router.get(path, target.value ? { status: target.value } : {}, {
                                preserveScroll: true,
                                preserveState: true,
                            })
                        }
                    >
                        <option value="">{t('Todos los estados')}</option>
                        {statuses.map(({ value, label }) => (
                            <option key={value} value={value}>
                                {t(label)}
                            </option>
                        ))}
                    </SelectField>
                }
            >
                {deliveries.length === 0 ? (
                    <EmptyState title={t('Sin entregas')}>
                        {filters.status
                            ? t('Ninguna entrega está en ese estado.')
                            : t('Todavía no se ha publicado ningún evento para este endpoint.')}
                    </EmptyState>
                ) : (
                    <DeliveryTable path={path} deliveries={deliveries} />
                )}
            </Card>

            <ConfirmDialog
                open={rotating}
                title={t('¿Rotar el secreto?')}
                description={t(
                    'La clave actual deja de servir en el acto: el receptor rechazará las entregas hasta que tenga la nueva.',
                )}
                confirmLabel={t('Rotar secreto')}
                onConfirm={() => router.post(`${path}/secret`)}
                onClose={() => setRotating(false)}
            />
        </AppLayout>
    );
}

function DeliveryTable({ path, deliveries }: { path: string; deliveries: Delivery[] }) {
    const t = useT();
    const dateTime = useDateTime();

    return (
        <div className="relative overflow-x-auto">
            <table className="w-full text-left text-sm">
                <caption className="sr-only">{t('Entregas del endpoint')}</caption>
                <thead className="border-b border-line text-muted">
                    <tr>
                        {['Evento', 'Estado', 'Intentos', 'Respuesta', 'Creada', 'Siguiente intento'].map((heading) => (
                            <th key={heading} scope="col" className="px-3 py-2 font-medium">
                                {t(heading)}
                            </th>
                        ))}
                        <th scope="col" className="px-3 py-2">
                            <span className="sr-only">{t('Acciones')}</span>
                        </th>
                    </tr>
                </thead>
                <tbody>
                    {deliveries.map((delivery) => (
                        <Fragment key={delivery.uuid}>
                            <tr>
                                <td className="px-3 py-2">
                                    <span className="block font-medium">{delivery.event}</span>
                                    <span className="font-mono text-xs text-muted">{delivery.uuid}</span>
                                </td>
                                <td className="px-3 py-2">
                                    <Badge color={colors[delivery.status]}>{t(delivery.status_label)}</Badge>
                                </td>
                                <td className="px-3 py-2">{delivery.attempts}</td>
                                <td className="px-3 py-2">{delivery.response_status ?? '—'}</td>
                                <td className="px-3 py-2 whitespace-nowrap">{dateTime(delivery.created_at)}</td>
                                <td className="px-3 py-2 whitespace-nowrap">{dateTime(delivery.next_attempt_at)}</td>
                                <td className="px-3 py-2 text-right">
                                    {delivery.retryable && (
                                        <Button
                                            variant="secondary"
                                            onClick={() =>
                                                router.post(
                                                    `${path}/deliveries/${delivery.uuid}/retry`,
                                                    {},
                                                    { preserveScroll: true },
                                                )
                                            }
                                        >
                                            {t('Reintentar')}
                                        </Button>
                                    )}
                                </td>
                            </tr>
                            <tr className="border-b border-line last:border-0">
                                <td colSpan={7} className="px-3 pb-3">
                                    <details>
                                        <summary className="cursor-pointer text-xs text-muted">
                                            {t('Ver payload y respuesta')}
                                        </summary>
                                        {delivery.last_error && (
                                            <p className="mt-2 text-sm break-words text-danger">
                                                {delivery.last_error}
                                            </p>
                                        )}
                                        <pre className="mt-2 overflow-x-auto rounded-md bg-canvas p-3 text-xs">
                                            {JSON.stringify(delivery.payload, null, 2)}
                                        </pre>
                                    </details>
                                </td>
                            </tr>
                        </Fragment>
                    ))}
                </tbody>
            </table>
        </div>
    );
}
