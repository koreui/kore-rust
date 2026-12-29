<script setup lang="ts">
import { Link, router, usePage } from '@inertiajs/vue3';
import { KoreButton, KoreDataTable, type KoreColumn, type KoreTableFilter } from '@kore-ui/vue';
import { useTableVisit, visitAsync } from '@kore-ui/vue/inertia';
import { Pencil, Plus, Trash2 } from '@lucide/vue';
import { computed } from 'vue';
import PageHeader from '@/components/PageHeader.vue';
import AppLayout from '@/layouts/AppLayout.vue';
import { useT } from '@/lib/t';
import { useCan } from '@/lib/use-can';
import type { Paginated, Role, RoleChoice } from '@/types';

defineOptions({ layout: AppLayout });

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

const { roles } = defineProps<{ users: Paginated<UserRow>; roles: RoleChoice[] }>();

const page = usePage();
const can = useCan();
const t = useT();

const filters: KoreTableFilter[] = [
    {
        key: 'role',
        label: t('Rol'),
        type: 'select',
        options: roles.map(({ value, label }) => ({ value, label: t(label) })),
    },
];
const table = useTableVisit({
    filters,
    only: ['users'],
    defaults: { perPage: 25, sorts: [{ key: 'created_at', direction: 'desc' }] },
});

const columns = computed<KoreColumn<UserRow>[]>(() => [
    { key: 'id', label: '#', sortable: true, width: 80 },
    {
        key: 'avatar',
        label: t('Avatar'),
        type: 'image',
        name: (user) => user.name,
        width: 72,
        hidden: !page.props.toggles.files,
    },
    { key: 'name', label: t('Usuario'), sortable: true, description: (user) => user.email },
    {
        key: 'role',
        label: t('Rol'),
        type: 'badge',
        format: (_, user) => t(user.role_label),
        colors: (_, user) => (user.role === 'Administrador' ? 'primary' : 'secondary'),
    },
    { key: 'created_at', label: t('Creado'), type: 'date', sortable: true },
    {
        key: 'actions',
        label: t('Acciones'),
        type: 'actions',
        actions: [
            {
                label: t('Editar'),
                icon: Pencil,
                href: (user) => `/users/${user.id}/edit`,
                hidden: (user) => !user.can.update,
            },
            {
                label: t('Eliminar'),
                icon: Trash2,
                color: 'destructive',
                separator: true,
                hidden: (user) => !user.can.delete,
                confirm: (user) => ({
                    title: t('¿Eliminar este usuario?'),
                    description: `${user.name} · ${user.email}`,
                    type: 'destructive',
                    confirmText: t('Eliminar'),
                }),
                run: (user) =>
                    visitAsync((visit) => router.delete(`/users/${user.id}`, { preserveScroll: true, ...visit })),
            },
        ],
    },
]);
</script>

<template>
    <PageHeader :title="t('Usuarios')">
        <KoreButton
            v-if="can('users.create')"
            :as="Link"
            href="/users/create"
            :icon="Plus"
            :label="t('Nuevo usuario')"
        />
    </PageHeader>

    <div class="rounded-xl border border-kore-border bg-kore-surface p-1">
        <KoreDataTable
            v-bind="table"
            state-key="users"
            :caption="t('Usuarios')"
            :columns="columns"
            :rows="users"
            :empty-text="t('Ningún usuario coincide con estos filtros.')"
        />
    </div>
</template>
