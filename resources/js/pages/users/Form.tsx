import { Link, router, useForm, usePage } from '@inertiajs/react';
import type { SubmitEvent } from 'react';
import { Badge } from '@/components/badge';
import { Button, buttonClass } from '@/components/button';
import { Card } from '@/components/card';
import { CheckboxField, SelectField, TextField } from '@/components/field';
import { SlotUpload, type CurrentFile } from '@/components/slot-upload';
import { AppLayout } from '@/layouts/app-layout';
import { useT } from '@/lib/t';
import { useCan } from '@/lib/use-can';
import type { Choice, Permission, Role, RoleChoice } from '@/types';
import type { AccountStatus } from '@/types/generated/AccountStatus';

interface AccountState {
    value: AccountStatus;
    label: string;
    can_change: boolean;
}

interface Props {
    user: { id: number; name: string; email: string; role: Role; permissions: Permission[] } | null;
    /** Sólo llega al editar y con `AUTH_INVITATIONS` encendido. */
    status: AccountState | null;
    avatar: CurrentFile | null;
    roles: RoleChoice[];
    permissions: { module: string; permissions: Choice<Permission>[] }[];
}

export default function UserForm({ user, status, avatar, roles, permissions }: Props) {
    const t = useT();
    const can = useCan();
    const { toggles } = usePage().props;
    const { data, setData, post, put, processing, errors } = useForm({
        name: user?.name ?? '',
        email: user?.email ?? '',
        password: '',
        password_confirmation: '',
        role: user?.role ?? ('Usuario' as Role),
        permissions: user?.permissions ?? ([] as Permission[]),
    });

    function submit(event: SubmitEvent) {
        event.preventDefault();

        if (user) {
            put(`/users/${user.id}`);
        } else {
            post('/users');
        }
    }

    const fromRole = roles.find(({ value }) => value === data.role)?.permissions ?? [];
    const permissionsError = Object.entries(errors).find(([field]) => field.startsWith('permissions'))?.[1];

    function toggle(changed: Permission[], checked: boolean) {
        const others = data.permissions.filter((permission) => !changed.includes(permission));

        setData('permissions', checked ? [...others, ...changed] : others);
    }

    return (
        <AppLayout title={user ? t('Editar usuario') : t('Crear usuario')}>
            {user && toggles.files && (
                <SlotUpload
                    action={`/users/${user.id}/avatar`}
                    current={avatar}
                    label={t('Foto de perfil')}
                    hint={t('PNG, JPG o WebP de hasta 2 MB.')}
                    accept="image/png,image/jpeg,image/webp"
                    maxKilobytes={2048}
                    className="mb-8 max-w-xl"
                />
            )}

            {user && status && <StatusPanel userId={user.id} {...status} />}

            <form onSubmit={submit} className="grid max-w-xl gap-5">
                <TextField
                    label={t('Nombre')}
                    value={data.name}
                    onChange={(event) => setData('name', event.target.value)}
                    autoComplete="off"
                    required
                    error={errors.name}
                />
                <TextField
                    label={t('Correo electrónico')}
                    type="email"
                    value={data.email}
                    onChange={(event) => setData('email', event.target.value)}
                    autoComplete="off"
                    required
                    error={errors.email}
                />
                <TextField
                    label={t('Contraseña')}
                    type="password"
                    value={data.password}
                    onChange={(event) => setData('password', event.target.value)}
                    autoComplete="new-password"
                    required={!user}
                    hint={
                        user
                            ? t('Déjala vacía para conservar la actual. Cambiarla cierra sus sesiones.')
                            : t('Al menos 10 caracteres, con letras y números.')
                    }
                    error={errors.password}
                />
                <TextField
                    label={t('Repite la contraseña')}
                    type="password"
                    value={data.password_confirmation}
                    onChange={(event) => setData('password_confirmation', event.target.value)}
                    autoComplete="new-password"
                    required={!user || data.password !== ''}
                />
                <SelectField
                    label={t('Rol')}
                    value={data.role}
                    onChange={(event) => setData('role', event.target.value as Role)}
                    error={errors.role}
                >
                    {roles.map(({ value, label }) => (
                        <option key={value} value={value}>
                            {t(label)}
                        </option>
                    ))}
                </SelectField>

                <fieldset className="grid gap-2">
                    <legend className="mb-1 text-sm font-medium">{t('Permisos')}</legend>
                    <p className="text-sm text-muted">
                        {t('Los del rol vienen marcados y no se quitan de uno en uno. Puedes sumar otros.')}
                    </p>
                    <div className="divide-y divide-line rounded-md border border-line bg-surface">
                        {permissions.map((group) => (
                            <PermissionModule
                                key={group.module}
                                {...group}
                                isChecked={(value) => fromRole.includes(value) || data.permissions.includes(value)}
                                isEditable={(value) => !fromRole.includes(value) && can(value)}
                                onToggle={toggle}
                            />
                        ))}
                    </div>
                    {permissionsError && <p className="text-sm text-danger">{permissionsError}</p>}
                </fieldset>

                <div className="flex gap-3">
                    <Button type="submit" disabled={processing}>
                        {t('Guardar')}
                    </Button>
                    <Link href="/users" className={buttonClass('secondary')}>
                        {t('Cancelar')}
                    </Link>
                </div>
            </form>
        </AppLayout>
    );
}

interface PermissionModuleProps {
    module: string;
    permissions: Choice<Permission>[];
    isChecked: (permission: Permission) => boolean;
    isEditable: (permission: Permission) => boolean;
    onToggle: (permissions: Permission[], checked: boolean) => void;
}

function PermissionModule({ module, permissions, isChecked, isEditable, onToggle }: PermissionModuleProps) {
    const t = useT();
    const editable = permissions.map(({ value }) => value).filter(isEditable);
    const allChecked = editable.every(isChecked);

    return (
        <div role="group" aria-label={t(module)} className="p-4">
            <div className="flex min-h-6 items-center justify-between gap-3 text-sm">
                <p className="font-semibold">{t(module)}</p>
                {editable.length > 1 && (
                    <button
                        type="button"
                        onClick={() => onToggle(editable, !allChecked)}
                        className="cursor-pointer text-accent underline"
                    >
                        {allChecked ? t('Quitar todos') : t('Marcar todos')}
                    </button>
                )}
            </div>
            <div className="mt-1 grid gap-x-4 sm:grid-cols-2">
                {permissions.map(({ value, label }) => (
                    <CheckboxField
                        key={value}
                        label={t(label)}
                        checked={isChecked(value)}
                        disabled={!isEditable(value)}
                        onChange={(event) => onToggle([value], event.target.checked)}
                    />
                ))}
            </div>
        </div>
    );
}

const statusColors = { pending: 'warning', active: 'success', suspended: 'danger' } as const;

interface StatusPanelProps extends AccountState {
    userId: number;
}

function StatusPanel({ userId, value, label, can_change }: StatusPanelProps) {
    const t = useT();
    const next = value === 'active' ? 'suspended' : 'active';

    return (
        <div className="max-w-xl">
            <Card
                title={t('Estado de la cuenta')}
                description={t('Quien no está activo no puede usar la aplicación.')}
                actions={<Badge color={statusColors[value]}>{t(label)}</Badge>}
            >
                {can_change ? (
                    <Button
                        variant={next === 'active' ? 'primary' : 'danger'}
                        onClick={() =>
                            router.put(`/users/${userId}/status`, { status: next }, { preserveScroll: true })
                        }
                    >
                        {next === 'active' ? t('Activar cuenta') : t('Suspender cuenta')}
                    </Button>
                ) : (
                    <p className="text-sm text-muted">{t('No puedes cambiar el estado de tu propia cuenta.')}</p>
                )}
            </Card>
        </div>
    );
}
