<script setup lang="ts">
import { Link, router } from '@inertiajs/vue3';
import { KoreButton, KoreDataTable, type KoreColumn, type KoreTableFilter } from '@kore-ui/vue';
import { useTableVisit, visitAsync } from '@kore-ui/vue/inertia';
import { Ban, Plus } from '@lucide/vue';
import PageHeader from '@/components/PageHeader.vue';
import AppLayout from '@/layouts/AppLayout.vue';
import { useT } from '@/lib/t';
import type { Paginated } from '@/types';

defineOptions({ layout: AppLayout });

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

defineProps<{ invitations: Paginated<InvitationRow> }>();

const t = useT();

const filters: KoreTableFilter[] = [
    {
        key: 'state',
        label: t('Estado'),
        type: 'select',
        options: [
            { value: 'available', label: t('Disponibles') },
            { value: 'closed', label: t('Cerrados') },
        ],
    },
];
const table = useTableVisit({
    filters,
    only: ['invitations'],
    defaults: { perPage: 25, sorts: [{ key: 'created_at', direction: 'desc' }] },
});

function state({ expired, exhausted }: InvitationRow) {
    if (expired) {
        return { label: t('Caducado'), color: 'muted' } as const;
    }

    return exhausted
        ? ({ label: t('Agotado'), color: 'warning' } as const)
        : ({ label: t('Disponible'), color: 'success' } as const);
}

const columns: KoreColumn<InvitationRow>[] = [
    { key: 'code', label: t('Código'), sortable: true, maxWidth: 160 },
    { key: 'role', label: t('Rol'), sortable: true, format: (_, invitation) => t(invitation.role) },
    { key: 'note', label: t('Nota'), maxWidth: 240, empty: '—' },
    {
        key: 'uses',
        label: t('Registros'),
        sortable: true,
        align: 'center',
        format: (_, { uses, max_uses }) => `${uses} / ${max_uses ?? t('sin límite')}`,
    },
    {
        key: 'expires_at',
        label: t('Caduca'),
        type: 'date',
        sortable: true,
        empty: '—',
        dateFormat: {
            day: '2-digit',
            month: '2-digit',
            year: 'numeric',
            hour: '2-digit',
            minute: '2-digit',
            hourCycle: 'h23',
        },
    },
    {
        key: 'expired',
        label: t('Estado'),
        type: 'badge',
        align: 'center',
        format: (_, invitation) => state(invitation).label,
        colors: (_, invitation) => state(invitation).color,
    },
    { key: 'created_at', label: t('Creado'), type: 'date', sortable: true },
    {
        key: 'actions',
        label: t('Acciones'),
        type: 'actions',
        display: 'inline',
        actions: [
            {
                label: t('Revocar'),
                icon: Ban,
                color: 'destructive',
                hidden: (invitation) => invitation.expired,
                confirm: (invitation) => ({
                    title: t('¿Revocar este código?'),
                    description: `${invitation.code} · ${t('Quien ya se registró con él conserva su cuenta.')}`,
                    type: 'destructive',
                    confirmText: t('Revocar'),
                }),
                run: (invitation) =>
                    visitAsync((visit) =>
                        router.delete(`/invitations/${invitation.id}`, { preserveScroll: true, ...visit }),
                    ),
            },
        ],
    },
];
</script>

<template>
    <PageHeader :title="t('Invitaciones')">
        <KoreButton :as="Link" href="/invitations/create" :icon="Plus" :label="t('Nueva invitación')" />
    </PageHeader>

    <div class="rounded-xl border border-kore-border bg-kore-surface p-1">
        <KoreDataTable
            v-bind="table"
            state-key="invitations"
            :caption="t('Invitaciones')"
            :columns="columns"
            :rows="invitations"
            :empty-text="t('Ningún código de invitación')"
        >
            <template #cell-code="{ row }">
                <span class="font-mono font-semibold">{{ row.code }}</span>
            </template>
        </KoreDataTable>
    </div>
</template>
