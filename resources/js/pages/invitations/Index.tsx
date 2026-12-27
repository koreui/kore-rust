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

interface InvitationRow {
    id: number;
    code: string;
    role: string;
    note: string | null;
    uses: number;
    max_uses: number | null;
    expires_at: string | null;
    expired: boolean;
    exhausted: boolean;
    created_at: string;
}

interface Props {
    invitations: Paginated<InvitationRow>;
    filters: {
        search: string | null;
        state: 'available' | 'closed' | null;
        sort: 'code' | 'role' | 'uses' | 'expires_at' | 'created_at' | null;
        ascending: boolean;
    };
}

export default function Index({ invitations, filters }: Props) {
    const t = useT();
    const dateTime = useDateTime();
    const [revoking, setRevoking] = useState<InvitationRow | null>(null);
    const { shown, toggle } = useColumns<'role' | 'note' | 'uses' | 'expires_at' | 'state' | 'created_at'>(
        'invitations',
    );
    const sorting = {
        href: '/invitations',
        current: filters.sort ?? 'created_at',
        ascending: filters.ascending,
        query: { search: filters.search, state: filters.state, per_page: String(invitations.per_page) },
    };

    return (
        <AppLayout
            title={t('Invitaciones')}
            actions={
                <Link href="/invitations/create" className={buttonClass()}>
                    {t('Nueva invitación')}
                </Link>
            }
        >
            <Form
                action="/invitations"
                method="get"
                options={{ preserveState: true }}
                className="grid items-end gap-4 sm:grid-cols-[1fr_12rem_auto]"
            >
                <input type="hidden" name="per_page" value={invitations.per_page} />
                <TextField label={t('Buscar por código o nota')} name="search" defaultValue={filters.search ?? ''} />
                <SelectField label={t('Estado')} name="state" defaultValue={filters.state ?? ''}>
                    <option value="">{t('Todos')}</option>
                    <option value="available">{t('Disponibles')}</option>
                    <option value="closed">{t('Cerrados')}</option>
                </SelectField>
                <Button type="submit" variant="secondary">
                    {t('Filtrar')}
                </Button>
            </Form>

            <ColumnPicker
                columns={[
                    { column: 'role', label: t('Rol') },
                    { column: 'note', label: t('Nota') },
                    { column: 'uses', label: t('Registros') },
                    { column: 'expires_at', label: t('Caduca') },
                    { column: 'state', label: t('Estado') },
                    { column: 'created_at', label: t('Creado') },
                ]}
                shown={shown}
                toggle={toggle}
            />

            {invitations.data.length === 0 ? (
                <EmptyState title={t('Ningún código de invitación')}>
                    {t('Crea uno para que alguien pueda registrarse.')}
                </EmptyState>
            ) : (
                <div className="relative overflow-x-auto rounded-md border border-line bg-surface">
                    <table className="w-full text-left text-sm">
                        <thead className="border-b border-line text-muted">
                            <tr>
                                <SortableHeader sort="code" label={t('Código')} {...sorting} />
                                {shown('role') && <SortableHeader sort="role" label={t('Rol')} {...sorting} />}
                                {shown('note') && (
                                    <th scope="col" className="px-4 py-3 font-medium">
                                        {t('Nota')}
                                    </th>
                                )}
                                {shown('uses') && <SortableHeader sort="uses" label={t('Registros')} {...sorting} />}
                                {shown('expires_at') && (
                                    <SortableHeader sort="expires_at" label={t('Caduca')} {...sorting} />
                                )}
                                {shown('state') && (
                                    <th scope="col" className="px-4 py-3 font-medium">
                                        {t('Estado')}
                                    </th>
                                )}
                                {shown('created_at') && (
                                    <SortableHeader sort="created_at" label={t('Creado')} {...sorting} />
                                )}
                                <th scope="col" className="px-4 py-3">
                                    <span className="sr-only">{t('Acciones')}</span>
                                </th>
                            </tr>
                        </thead>
                        <tbody className="divide-y divide-line">
                            {invitations.data.map((invitation) => (
                                <tr key={invitation.id}>
                                    <td className="px-4 py-2 font-mono font-semibold">{invitation.code}</td>
                                    {shown('role') && <td className="px-4 py-2">{t(invitation.role)}</td>}
                                    {shown('note') && (
                                        <td className="max-w-60 truncate px-4 py-2">{invitation.note ?? '—'}</td>
                                    )}
                                    {shown('uses') && (
                                        <td className="px-4 py-2 whitespace-nowrap tabular-nums">
                                            {invitation.uses} / {invitation.max_uses ?? t('sin límite')}
                                        </td>
                                    )}
                                    {shown('expires_at') && (
                                        <td className="px-4 py-2 whitespace-nowrap">
                                            {dateTime(invitation.expires_at)}
                                        </td>
                                    )}
                                    {shown('state') && (
                                        <td className="px-4 py-2">
                                            <State invitation={invitation} />
                                        </td>
                                    )}
                                    {shown('created_at') && (
                                        <td className="px-4 py-2 whitespace-nowrap">
                                            {dateTime(invitation.created_at)}
                                        </td>
                                    )}
                                    <td className="px-4 py-2 text-right">
                                        {!invitation.expired && (
                                            <Button
                                                variant="danger"
                                                aria-label={t('Revocar :name', { name: invitation.code })}
                                                onClick={() => setRevoking(invitation)}
                                            >
                                                {t('Revocar')}
                                            </Button>
                                        )}
                                    </td>
                                </tr>
                            ))}
                        </tbody>
                    </table>
                </div>
            )}

            <TableFooter page={invitations} />

            <ConfirmDialog
                open={revoking !== null}
                title={t('¿Revocar el código :code?', { code: revoking?.code ?? '' })}
                description={t('Quien ya se registró con él conserva su cuenta.')}
                confirmLabel={t('Revocar')}
                onConfirm={() => revoking && router.delete(`/invitations/${revoking.id}`, { preserveScroll: true })}
                onClose={() => setRevoking(null)}
            />
        </AppLayout>
    );
}

function State({ invitation }: { invitation: InvitationRow }) {
    const t = useT();

    if (invitation.expired) {
        return <Badge>{t('Caducado')}</Badge>;
    }

    return invitation.exhausted ? (
        <Badge color="warning">{t('Agotado')}</Badge>
    ) : (
        <Badge color="success">{t('Disponible')}</Badge>
    );
}
