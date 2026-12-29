<script setup lang="ts">
import { Link, router } from '@inertiajs/vue3';
import { KoreButton, KoreDataTable, type KoreColumn, type KoreTableFilter } from '@kore-ui/vue';
import { useTableVisit, visitAsync } from '@kore-ui/vue/inertia';
import { List, Pencil, Plus, Trash2 } from '@lucide/vue';
import PageHeader from '@/components/PageHeader.vue';
import AppLayout from '@/layouts/AppLayout.vue';
import { useT } from '@/lib/t';
import type { Paginated } from '@/types';

defineOptions({ layout: AppLayout });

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

defineProps<{ endpoints: Paginated<EndpointRow> }>();

const t = useT();

const filters: KoreTableFilter[] = [
    {
        key: 'active',
        label: t('Estado'),
        type: 'select',
        options: [
            { value: '1', label: t('Activo') },
            { value: '0', label: t('Inactivo') },
        ],
    },
];
const table = useTableVisit({
    filters,
    only: ['endpoints'],
    defaults: { perPage: 25, sorts: [{ key: 'created_at', direction: 'desc' }] },
});

const columns: KoreColumn<EndpointRow>[] = [
    { key: 'name', label: t('Nombre'), sortable: true, description: (endpoint) => endpoint.url },
    {
        key: 'events',
        label: t('Eventos'),
        width: 120,
        format: (_, endpoint) => (endpoint.all_events ? t('Todos') : String(endpoint.events)),
    },
    {
        key: 'active',
        label: t('Estado'),
        type: 'badge',
        width: 120,
        format: (_, endpoint) => (endpoint.active ? t('Activo') : t('Inactivo')),
        colors: (_, endpoint) => (endpoint.active ? 'success' : 'muted'),
    },
    { key: 'open_deliveries', sortKey: 'open', label: t('En cola'), sortable: true, width: 110 },
    { key: 'created_at', label: t('Creado'), type: 'date', sortable: true },
    {
        key: 'actions',
        label: t('Acciones'),
        type: 'actions',
        actions: [
            { label: t('Ver entregas'), icon: List, href: (endpoint) => `/webhooks/${endpoint.uuid}` },
            { label: t('Editar'), icon: Pencil, href: (endpoint) => `/webhooks/${endpoint.uuid}/edit` },
            {
                label: t('Eliminar'),
                icon: Trash2,
                color: 'destructive',
                separator: true,
                confirm: (endpoint) => ({
                    title: t('¿Eliminar este endpoint y todas sus entregas?'),
                    description: endpoint.name,
                    type: 'destructive',
                    confirmText: t('Eliminar'),
                }),
                run: (endpoint) =>
                    visitAsync((visit) =>
                        router.delete(`/webhooks/${endpoint.uuid}`, { preserveScroll: true, ...visit }),
                    ),
            },
        ],
    },
];
</script>

<template>
    <PageHeader :title="t('Webhooks')">
        <KoreButton :as="Link" href="/webhooks/create" :icon="Plus" :label="t('Nuevo endpoint')" />
    </PageHeader>

    <div class="rounded-xl border border-kore-border bg-kore-surface p-1">
        <KoreDataTable
            v-bind="table"
            state-key="webhooks"
            row-key="uuid"
            :caption="t('Webhooks')"
            :columns="columns"
            :rows="endpoints"
            :empty-text="t('Ningún endpoint')"
        />
    </div>
</template>
