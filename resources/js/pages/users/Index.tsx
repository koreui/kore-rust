import { Form, Link, router, usePage } from '@inertiajs/react';
import { useState } from 'react';
import { Avatar } from '@/components/avatar';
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
import { useCan } from '@/lib/use-can';
import type { Paginated, Role, RoleChoice } from '@/types';

interface UserRow {
    id: number;
    name: string;
    email: string;
    role: Role;
    role_label: string;
    created_at: string;
    avatar: string | null;
    can: { update: boolean; delete: boolean };
}

interface Props {
    users: Paginated<UserRow>;
    filters: { search: string | null; role: Role | null };
    order: { sort: 'id' | 'name' | 'created_at' | null; ascending: boolean };
    roles: RoleChoice[];
}

export default function Index({ users, filters, order, roles }: Props) {
    const can = useCan();
    const t = useT();
    const dateTime = useDateTime();
    const { toggles } = usePage().props;
    const [deleting, setDeleting] = useState<UserRow | null>(null);
    const { shown, toggle } = useColumns<'id' | 'role' | 'created_at'>('users');
    const sorting = {
        href: '/users',
        current: order.sort ?? 'created_at',
        ascending: order.ascending,
        query: { search: filters.search, role: filters.role, per_page: String(users.per_page) },
    };

    return (
        <AppLayout
            title={t('Usuarios')}
            actions={
                can('users.create') && (
                    <Link href="/users/create" className={buttonClass()}>
                        {t('Crear usuario')}
                    </Link>
                )
            }
        >
            <Form
                action="/users"
                method="get"
                options={{ preserveState: true }}
                className="grid items-end gap-4 sm:grid-cols-[1fr_12rem_auto]"
            >
                <input type="hidden" name="per_page" value={users.per_page} />
                <TextField label={t('Buscar por nombre o correo')} name="search" defaultValue={filters.search ?? ''} />
                <SelectField label={t('Rol')} name="role" defaultValue={filters.role ?? ''}>
                    <option value="">{t('Todos')}</option>
                    {roles.map(({ value, label }) => (
                        <option key={value} value={value}>
                            {t(label)}
                        </option>
                    ))}
                </SelectField>
                <Button type="submit" variant="secondary">
                    {t('Filtrar')}
                </Button>
            </Form>

            <ColumnPicker
                columns={[
                    { column: 'id', label: t('Identificador') },
                    { column: 'role', label: t('Rol') },
                    { column: 'created_at', label: t('Creado') },
                ]}
                shown={shown}
                toggle={toggle}
            />

            {users.data.length === 0 ? (
                <EmptyState title={t('Ningún usuario coincide con estos filtros.')} />
            ) : (
                <div className="relative overflow-x-auto rounded-md border border-line bg-surface">
                    <table className="w-full text-left text-sm">
                        <thead className="border-b border-line text-muted">
                            <tr>
                                {shown('id') && <SortableHeader sort="id" label="#" {...sorting} />}
                                {toggles.files && (
                                    <th scope="col" className="w-0 py-3 pl-4 font-medium">
                                        <span className="sr-only">{t('Avatar')}</span>
                                    </th>
                                )}
                                <SortableHeader sort="name" label={t('Usuario')} {...sorting} />
                                {shown('role') && (
                                    <th scope="col" className="px-4 py-3 font-medium">
                                        {t('Rol')}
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
                            {users.data.map((user) => (
                                <tr key={user.id}>
                                    {shown('id') && <td className="px-4 py-2 text-muted tabular-nums">{user.id}</td>}
                                    {toggles.files && (
                                        <td className="py-2 pl-4">
                                            <Avatar name={user.name} src={user.avatar} />
                                        </td>
                                    )}
                                    <td className="px-4 py-2">
                                        <span className="block font-medium">{user.name}</span>
                                        <span className="text-muted">{user.email}</span>
                                    </td>
                                    {shown('role') && (
                                        <td className="px-4 py-2">
                                            <Badge color={user.role === 'Administrador' ? 'accent' : 'neutral'}>
                                                {t(user.role_label)}
                                            </Badge>
                                        </td>
                                    )}
                                    {shown('created_at') && (
                                        <td className="px-4 py-2 whitespace-nowrap">{dateTime(user.created_at)}</td>
                                    )}
                                    <td className="px-4 py-2">
                                        <div className="flex items-center justify-end gap-2">
                                            {user.can.update && (
                                                <Link
                                                    href={`/users/${user.id}/edit`}
                                                    className={buttonClass('secondary')}
                                                >
                                                    {t('Editar')}
                                                </Link>
                                            )}
                                            {user.can.delete && (
                                                <Button
                                                    variant="danger"
                                                    aria-label={t('Eliminar :name', { name: user.name })}
                                                    onClick={() => setDeleting(user)}
                                                >
                                                    {t('Eliminar')}
                                                </Button>
                                            )}
                                        </div>
                                    </td>
                                </tr>
                            ))}
                        </tbody>
                    </table>
                </div>
            )}

            <TableFooter page={users} />

            <ConfirmDialog
                open={deleting !== null}
                title={t('¿Eliminar este usuario?')}
                description={deleting ? `${deleting.name} · ${deleting.email}` : undefined}
                confirmLabel={t('Eliminar')}
                onConfirm={() => deleting && router.delete(`/users/${deleting.id}`, { preserveScroll: true })}
                onClose={() => setDeleting(null)}
            />
        </AppLayout>
    );
}
