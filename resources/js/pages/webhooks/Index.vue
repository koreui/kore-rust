<script setup lang="ts">
import { Form, Link, router } from '@inertiajs/vue3';
import { computed, shallowRef } from 'vue';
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
import { useColumns } from '@/lib/use-columns';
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

interface Props {
    endpoints: Paginated<EndpointRow>;
    filters: {
        search: string | null;
        active: boolean | null;
        sort: 'name' | 'open' | 'created_at' | null;
        ascending: boolean;
    };
}

const { endpoints, filters } = defineProps<Props>();

const t = useT();
const dateTime = useDateTime();
const deleting = shallowRef<EndpointRow | null>(null);
const { shown, toggle } = useColumns<'events' | 'state' | 'open' | 'created_at'>('webhooks');
const sorting = computed(() => ({
    href: '/webhooks',
    current: filters.sort ?? 'created_at',
    ascending: filters.ascending,
    query: { search: filters.search, active: filters.active?.toString(), per_page: String(endpoints.per_page) },
}));

function remove() {
    if (deleting.value) {
        router.delete(`/webhooks/${deleting.value.uuid}`, { preserveScroll: true });
    }
}
</script>

<template>
    <AppLayout :title="t('Webhooks')">
        <template #actions>
            <Link href="/webhooks/create" :class="buttonClass()">{{ t('Crear endpoint') }}</Link>
        </template>

        <Form
            action="/webhooks"
            method="get"
            :options="{ preserveState: true }"
            class="grid items-end gap-4 sm:grid-cols-[1fr_12rem_auto]"
        >
            <input type="hidden" name="per_page" :value="endpoints.per_page" />
            <TextField :label="t('Buscar por nombre o URL')" name="search" :default-value="filters.search ?? ''" />
            <SelectField :label="t('Estado')" name="active" :default-value="filters.active?.toString() ?? ''">
                <option value="">{{ t('Todos') }}</option>
                <option value="true">{{ t('Activo') }}</option>
                <option value="false">{{ t('Inactivo') }}</option>
            </SelectField>
            <Button type="submit" variant="secondary">{{ t('Filtrar') }}</Button>
        </Form>

        <ColumnPicker
            :columns="[
                { column: 'events', label: t('Eventos') },
                { column: 'state', label: t('Estado') },
                { column: 'open', label: t('En cola') },
                { column: 'created_at', label: t('Creado') },
            ]"
            :shown="shown"
            :toggle="toggle"
        />

        <EmptyState v-if="endpoints.data.length === 0" :title="t('Ningún endpoint')">
            {{ t('Da de alta uno para avisar a otro sistema de lo que ocurre aquí.') }}
        </EmptyState>
        <div v-else class="relative overflow-x-auto rounded-md border border-line bg-surface">
            <table class="w-full text-left text-sm">
                <thead class="border-b border-line text-muted">
                    <tr>
                        <SortableHeader sort="name" :label="t('Nombre')" v-bind="sorting" />
                        <th v-if="shown('events')" scope="col" class="px-4 py-3 font-medium">{{ t('Eventos') }}</th>
                        <th v-if="shown('state')" scope="col" class="px-4 py-3 font-medium">{{ t('Estado') }}</th>
                        <SortableHeader v-if="shown('open')" sort="open" :label="t('En cola')" v-bind="sorting" />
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
                    <tr v-for="endpoint in endpoints.data" :key="endpoint.uuid">
                        <td class="max-w-xs px-4 py-2">
                            <Link :href="`/webhooks/${endpoint.uuid}`" class="block font-medium hover:underline">
                                {{ endpoint.name }}
                            </Link>
                            <span class="block truncate text-muted">{{ endpoint.url }}</span>
                        </td>
                        <td v-if="shown('events')" class="px-4 py-2">
                            {{ endpoint.all_events ? t('Todos') : endpoint.events }}
                        </td>
                        <td v-if="shown('state')" class="px-4 py-2">
                            <Badge :color="endpoint.active ? 'success' : 'neutral'">
                                {{ endpoint.active ? t('Activo') : t('Inactivo') }}
                            </Badge>
                        </td>
                        <td v-if="shown('open')" class="px-4 py-2">{{ endpoint.open_deliveries }}</td>
                        <td v-if="shown('created_at')" class="px-4 py-2 whitespace-nowrap">
                            {{ dateTime(endpoint.created_at) }}
                        </td>
                        <td class="px-4 py-2">
                            <div class="flex items-center justify-end gap-2">
                                <Link :href="`/webhooks/${endpoint.uuid}/edit`" :class="buttonClass('secondary')">
                                    {{ t('Editar') }}
                                </Link>
                                <Button
                                    variant="danger"
                                    :aria-label="t('Eliminar :name', { name: endpoint.name })"
                                    @click="deleting = endpoint"
                                >
                                    {{ t('Eliminar') }}
                                </Button>
                            </div>
                        </td>
                    </tr>
                </tbody>
            </table>
        </div>

        <TableFooter :page="endpoints" />

        <ConfirmDialog
            :open="deleting !== null"
            :title="t('¿Eliminar este endpoint y todas sus entregas?')"
            :description="deleting?.name"
            :confirm-label="t('Eliminar')"
            @confirm="remove"
            @close="deleting = null"
        />
    </AppLayout>
</template>
