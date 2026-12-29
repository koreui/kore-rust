<script setup lang="ts">
import { Form, Link, router, usePage } from '@inertiajs/vue3';
import { computed, shallowRef } from 'vue';
import Avatar from '@/components/Avatar.vue';
import Badge from '@/components/Badge.vue';
import Button from '@/components/Button.vue';
import ColumnPicker from '@/components/ColumnPicker.vue';
import ConfirmDialog from '@/components/ConfirmDialog.vue';
import EmptyState from '@/components/EmptyState.vue';
import SelectField from '@/components/SelectField.vue';
import SortableHeader from '@/components/SortableHeader.vue';
import TableFooter from '@/components/TableFooter.vue';
import TextField from '@/components/TextField.vue';
import AppLayout from '@/layouts/AppLayout.vue';
import { buttonClass } from '@/lib/button';
import { useDateTime } from '@/lib/dates';
import { useT } from '@/lib/t';
import { useCan } from '@/lib/use-can';
import { useColumns } from '@/lib/use-columns';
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

const { users, filters, order } = defineProps<Props>();

const page = usePage();
const can = useCan();
const t = useT();
const dateTime = useDateTime();
const deleting = shallowRef<UserRow | null>(null);
const { shown, toggle } = useColumns<'id' | 'role' | 'created_at'>('users');
const sorting = computed(() => ({
    href: '/users',
    current: order.sort ?? 'created_at',
    ascending: order.ascending,
    query: { search: filters.search, role: filters.role, per_page: String(users.per_page) },
}));

function remove() {
    if (deleting.value) {
        router.delete(`/users/${deleting.value.id}`, { preserveScroll: true });
    }
}
</script>

<template>
    <AppLayout :title="t('Usuarios')">
        <template #actions>
            <Link v-if="can('users.create')" href="/users/create" :class="buttonClass()">
                {{ t('Crear usuario') }}
            </Link>
        </template>

        <Form
            action="/users"
            method="get"
            :options="{ preserveState: true }"
            class="grid items-end gap-4 sm:grid-cols-[1fr_12rem_auto]"
        >
            <input type="hidden" name="per_page" :value="users.per_page" />
            <TextField :label="t('Buscar por nombre o correo')" name="search" :default-value="filters.search ?? ''" />
            <SelectField :label="t('Rol')" name="role" :default-value="filters.role ?? ''">
                <option value="">{{ t('Todos') }}</option>
                <option v-for="{ value, label } in roles" :key="value" :value="value">{{ t(label) }}</option>
            </SelectField>
            <Button type="submit" variant="secondary">{{ t('Filtrar') }}</Button>
        </Form>

        <ColumnPicker
            :columns="[
                { column: 'id', label: t('Identificador') },
                { column: 'role', label: t('Rol') },
                { column: 'created_at', label: t('Creado') },
            ]"
            :shown="shown"
            :toggle="toggle"
        />

        <EmptyState v-if="users.data.length === 0" :title="t('Ningún usuario coincide con estos filtros.')" />
        <div v-else class="relative overflow-x-auto rounded-md border border-line bg-surface">
            <table class="w-full text-left text-sm">
                <thead class="border-b border-line text-muted">
                    <tr>
                        <SortableHeader v-if="shown('id')" sort="id" label="#" v-bind="sorting" />
                        <th v-if="page.props.toggles.files" scope="col" class="w-0 py-3 pl-4 font-medium">
                            <span class="sr-only">{{ t('Avatar') }}</span>
                        </th>
                        <SortableHeader sort="name" :label="t('Usuario')" v-bind="sorting" />
                        <th v-if="shown('role')" scope="col" class="px-4 py-3 font-medium">{{ t('Rol') }}</th>
                        <SortableHeader
                            v-if="shown('created_at')"
                            sort="created_at"
                            :label="t('Creado')"
                            v-bind="sorting"
                        />
                        <th scope="col" class="px-4 py-3">
                            <span class="sr-only">{{ t('Acciones') }}</span>
                        </th>
                    </tr>
                </thead>
                <tbody class="divide-y divide-line">
                    <tr v-for="user in users.data" :key="user.id">
                        <td v-if="shown('id')" class="px-4 py-2 text-muted tabular-nums">{{ user.id }}</td>
                        <td v-if="page.props.toggles.files" class="py-2 pl-4">
                            <Avatar :name="user.name" :src="user.avatar" />
                        </td>
                        <td class="px-4 py-2">
                            <span class="block font-medium">{{ user.name }}</span>
                            <span class="text-muted">{{ user.email }}</span>
                        </td>
                        <td v-if="shown('role')" class="px-4 py-2">
                            <Badge :color="user.role === 'Administrador' ? 'accent' : 'neutral'">
                                {{ t(user.role_label) }}
                            </Badge>
                        </td>
                        <td v-if="shown('created_at')" class="px-4 py-2 whitespace-nowrap">
                            {{ dateTime(user.created_at) }}
                        </td>
                        <td class="px-4 py-2">
                            <div class="flex items-center justify-end gap-2">
                                <Link
                                    v-if="user.can.update"
                                    :href="`/users/${user.id}/edit`"
                                    :class="buttonClass('secondary')"
                                >
                                    {{ t('Editar') }}
                                </Link>
                                <Button
                                    v-if="user.can.delete"
                                    variant="danger"
                                    :aria-label="t('Eliminar :name', { name: user.name })"
                                    @click="deleting = user"
                                >
                                    {{ t('Eliminar') }}
                                </Button>
                            </div>
                        </td>
                    </tr>
                </tbody>
            </table>
        </div>

        <TableFooter :page="users" />

        <ConfirmDialog
            :open="deleting !== null"
            :title="t('¿Eliminar este usuario?')"
            :description="deleting ? `${deleting.name} · ${deleting.email}` : undefined"
            :confirm-label="t('Eliminar')"
            @confirm="remove"
            @close="deleting = null"
        />
    </AppLayout>
</template>
