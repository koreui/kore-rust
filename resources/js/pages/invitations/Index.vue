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

const { invitations, filters } = defineProps<Props>();

const t = useT();
const dateTime = useDateTime();
const revoking = shallowRef<InvitationRow | null>(null);
const { shown, toggle } = useColumns<'role' | 'note' | 'uses' | 'expires_at' | 'state' | 'created_at'>('invitations');
const sorting = computed(() => ({
    href: '/invitations',
    current: filters.sort ?? 'created_at',
    ascending: filters.ascending,
    query: { search: filters.search, state: filters.state, per_page: String(invitations.per_page) },
}));

function revoke() {
    if (revoking.value) {
        router.delete(`/invitations/${revoking.value.id}`, { preserveScroll: true });
    }
}
</script>

<template>
    <AppLayout :title="t('Invitaciones')">
        <template #actions>
            <Link href="/invitations/create" :class="buttonClass()">{{ t('Nueva invitación') }}</Link>
        </template>

        <Form
            action="/invitations"
            method="get"
            :options="{ preserveState: true }"
            class="grid items-end gap-4 sm:grid-cols-[1fr_12rem_auto]"
        >
            <input type="hidden" name="per_page" :value="invitations.per_page" />
            <TextField :label="t('Buscar por código o nota')" name="search" :default-value="filters.search ?? ''" />
            <SelectField :label="t('Estado')" name="state" :default-value="filters.state ?? ''">
                <option value="">{{ t('Todos') }}</option>
                <option value="available">{{ t('Disponibles') }}</option>
                <option value="closed">{{ t('Cerrados') }}</option>
            </SelectField>
            <Button type="submit" variant="secondary">{{ t('Filtrar') }}</Button>
        </Form>

        <ColumnPicker
            :columns="[
                { column: 'role', label: t('Rol') },
                { column: 'note', label: t('Nota') },
                { column: 'uses', label: t('Registros') },
                { column: 'expires_at', label: t('Caduca') },
                { column: 'state', label: t('Estado') },
                { column: 'created_at', label: t('Creado') },
            ]"
            :shown="shown"
            :toggle="toggle"
        />

        <EmptyState v-if="invitations.data.length === 0" :title="t('Ningún código de invitación')">
            {{ t('Crea uno para que alguien pueda registrarse.') }}
        </EmptyState>
        <div v-else class="relative overflow-x-auto rounded-md border border-line bg-surface">
            <table class="w-full text-left text-sm">
                <thead class="border-b border-line text-muted">
                    <tr>
                        <SortableHeader sort="code" :label="t('Código')" v-bind="sorting" />
                        <SortableHeader v-if="shown('role')" sort="role" :label="t('Rol')" v-bind="sorting" />
                        <th v-if="shown('note')" scope="col" class="px-4 py-3 font-medium">{{ t('Nota') }}</th>
                        <SortableHeader v-if="shown('uses')" sort="uses" :label="t('Registros')" v-bind="sorting" />
                        <SortableHeader
                            v-if="shown('expires_at')"
                            sort="expires_at"
                            :label="t('Caduca')"
                            v-bind="sorting"
                        />
                        <th v-if="shown('state')" scope="col" class="px-4 py-3 font-medium">{{ t('Estado') }}</th>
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
                    <tr v-for="invitation in invitations.data" :key="invitation.id">
                        <td class="px-4 py-2 font-mono font-semibold">{{ invitation.code }}</td>
                        <td v-if="shown('role')" class="px-4 py-2">{{ t(invitation.role) }}</td>
                        <td v-if="shown('note')" class="max-w-60 truncate px-4 py-2">{{ invitation.note ?? '—' }}</td>
                        <td v-if="shown('uses')" class="px-4 py-2 whitespace-nowrap tabular-nums">
                            {{ invitation.uses }} / {{ invitation.max_uses ?? t('sin límite') }}
                        </td>
                        <td v-if="shown('expires_at')" class="px-4 py-2 whitespace-nowrap">
                            {{ dateTime(invitation.expires_at) }}
                        </td>
                        <td v-if="shown('state')" class="px-4 py-2">
                            <Badge v-if="invitation.expired">{{ t('Caducado') }}</Badge>
                            <Badge v-else-if="invitation.exhausted" color="warning">{{ t('Agotado') }}</Badge>
                            <Badge v-else color="success">{{ t('Disponible') }}</Badge>
                        </td>
                        <td v-if="shown('created_at')" class="px-4 py-2 whitespace-nowrap">
                            {{ dateTime(invitation.created_at) }}
                        </td>
                        <td class="px-4 py-2 text-right">
                            <Button
                                v-if="!invitation.expired"
                                variant="danger"
                                :aria-label="t('Revocar :name', { name: invitation.code })"
                                @click="revoking = invitation"
                            >
                                {{ t('Revocar') }}
                            </Button>
                        </td>
                    </tr>
                </tbody>
            </table>
        </div>

        <TableFooter :page="invitations" />

        <ConfirmDialog
            :open="revoking !== null"
            :title="t('¿Revocar el código :code?', { code: revoking?.code ?? '' })"
            :description="t('Quien ya se registró con él conserva su cuenta.')"
            :confirm-label="t('Revocar')"
            @confirm="revoke"
            @close="revoking = null"
        />
    </AppLayout>
</template>
