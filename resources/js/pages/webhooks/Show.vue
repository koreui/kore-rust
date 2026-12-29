<script setup lang="ts">
import { Link, router } from '@inertiajs/vue3';
import {
    KoreAlert,
    KoreBadge,
    KoreButton,
    KoreCard,
    KoreClipboard,
    KoreEmptyState,
    KoreSelect,
    useConfirm,
} from '@kore-ui/vue';
import { visitAsync } from '@kore-ui/vue/inertia';
import { Inbox, KeyRound, Pencil, RefreshCw } from '@lucide/vue';
import { computed } from 'vue';
import PageHeader from '@/components/PageHeader.vue';
import AppLayout from '@/layouts/AppLayout.vue';
import { useDateTime } from '@/lib/dates';
import { useT } from '@/lib/t';
import type { Choice } from '@/types';

defineOptions({ layout: AppLayout });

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

const colors = { pending: 'secondary', failed: 'warning', delivered: 'success', exhausted: 'destructive' } as const;

const { endpoint, statuses } = defineProps<Props>();

const t = useT();
const dateTime = useDateTime();
const confirm = useConfirm();
const path = computed(() => `/webhooks/${endpoint.uuid}`);
const events = computed(() =>
    endpoint.subscribed_events.includes('*') ? [t('Todos los eventos')] : endpoint.subscribed_events,
);
const statusOptions = computed(() => [
    { value: '' as const, label: t('Todos los estados') },
    ...statuses.map(({ value, label }) => ({ value, label: t(label) })),
]);
const headings = computed(() => [
    t('Evento'),
    t('Estado'),
    t('Intentos'),
    t('Respuesta'),
    t('Creada'),
    t('Siguiente intento'),
    t('Acciones'),
]);

function filter(status: DeliveryStatus | '' | null | undefined) {
    router.get(path.value, status ? { status } : {}, { preserveScroll: true, preserveState: true });
}

function retry(delivery: Delivery) {
    return visitAsync((visit) =>
        router.post(`${path.value}/deliveries/${delivery.uuid}/retry`, {}, { preserveScroll: true, ...visit }),
    );
}

function rotate() {
    return confirm({
        title: t('¿Rotar el secreto?'),
        description: t(
            'La clave actual deja de servir en el acto: el receptor rechazará las entregas hasta que tenga la nueva.',
        ),
        type: 'destructive',
        confirmText: t('Rotar secreto'),
        onConfirm: () => visitAsync((visit) => router.post(`${path.value}/secret`, {}, visit)),
    });
}
</script>

<template>
    <PageHeader :title="t('Endpoint de webhooks')" />

    <div class="space-y-6">
        <KoreCard v-if="secret" :title="t('Secreto de firma')" title-as="h2">
            <div class="space-y-3">
                <KoreAlert
                    type="warning"
                    title-as="p"
                    :title="t('Cópialo ahora')"
                    :description="
                        t(
                            'No se vuelve a mostrar. Es la clave con la que el receptor verifica la cabecera X-Kore-Signature.',
                        )
                    "
                />

                <KoreClipboard :text="secret" :label="t('Secreto')" class="w-full" />
            </div>
        </KoreCard>

        <KoreCard :title="endpoint.name" title-as="h2" :subtitle="endpoint.url">
            <div class="space-y-4">
                <div class="flex flex-wrap items-center gap-2">
                    <KoreBadge
                        :label="endpoint.active ? t('Activo') : t('Inactivo')"
                        :color="endpoint.active ? 'success' : 'muted'"
                    />
                    <KoreBadge v-for="event in events" :key="event" :label="event" color="info" variant="outline" />
                </div>

                <dl class="grid grid-cols-1 gap-3 text-sm sm:grid-cols-2">
                    <div>
                        <dt class="text-kore-muted-fg">{{ t('Identificador público') }}</dt>
                        <dd class="font-mono">{{ endpoint.uuid }}</dd>
                    </div>
                    <div>
                        <dt class="text-kore-muted-fg">{{ t('Creado') }}</dt>
                        <dd>{{ dateTime(endpoint.created_at) }}</dd>
                    </div>
                </dl>

                <div class="flex flex-wrap gap-2">
                    <KoreBadge
                        v-for="{ status, label, count } in summary"
                        :key="status"
                        :label="`${t(label)}: ${count}`"
                        :color="colors[status]"
                    />
                </div>
            </div>

            <template #footer>
                <div class="flex flex-wrap justify-end gap-2">
                    <KoreButton :as="Link" href="/webhooks" variant="ghost" :label="t('Volver al listado')" />
                    <KoreButton
                        :as="Link"
                        :href="`${path}/edit`"
                        variant="outline"
                        :icon="Pencil"
                        :label="t('Editar')"
                    />
                    <KoreButton
                        variant="outline"
                        color="destructive"
                        :icon="KeyRound"
                        :label="t('Rotar secreto')"
                        @click="rotate"
                    />
                </div>
            </template>
        </KoreCard>

        <KoreCard
            :title="t('Últimas entregas')"
            title-as="h2"
            :subtitle="t('Las 50 más recientes. Lo que ya no está aquí se lo llevó webhooks:prune.')"
        >
            <div class="space-y-4">
                <KoreSelect
                    :model-value="filters.status ?? ''"
                    :label="t('Estado')"
                    :options="statusOptions"
                    native
                    @update:model-value="filter"
                />

                <KoreEmptyState
                    v-if="deliveries.length === 0"
                    :title="t('Sin entregas')"
                    title-as="h3"
                    :description="
                        filters.status
                            ? t('Ninguna entrega está en ese estado.')
                            : t('Todavía no se ha publicado ningún evento para este endpoint.')
                    "
                    :icon="Inbox"
                />
                <div v-else class="relative overflow-x-auto">
                    <table class="w-full text-sm">
                        <caption class="sr-only">
                            {{ t('Entregas del endpoint') }}
                        </caption>
                        <thead>
                            <tr class="border-b border-kore-border text-left text-xs text-kore-muted-fg">
                                <th
                                    v-for="heading in headings"
                                    :key="heading"
                                    scope="col"
                                    class="px-3 py-2 font-medium"
                                >
                                    {{ heading }}
                                </th>
                            </tr>
                        </thead>
                        <tbody class="divide-y divide-kore-border">
                            <template v-for="delivery in deliveries" :key="delivery.uuid">
                                <tr>
                                    <td class="px-3 py-2">
                                        <div class="font-medium">{{ delivery.event }}</div>
                                        <div class="font-mono text-xs text-kore-muted-fg">{{ delivery.uuid }}</div>
                                    </td>
                                    <td class="px-3 py-2">
                                        <KoreBadge :label="t(delivery.status_label)" :color="colors[delivery.status]" />
                                    </td>
                                    <td class="px-3 py-2">{{ delivery.attempts }}</td>
                                    <td class="px-3 py-2">{{ delivery.response_status ?? '—' }}</td>
                                    <td class="px-3 py-2 whitespace-nowrap">{{ dateTime(delivery.created_at) }}</td>
                                    <td class="px-3 py-2 whitespace-nowrap">
                                        {{ dateTime(delivery.next_attempt_at) }}
                                    </td>
                                    <td class="px-3 py-2">
                                        <KoreButton
                                            v-if="delivery.retryable"
                                            size="sm"
                                            variant="outline"
                                            :icon="RefreshCw"
                                            :label="t('Reintentar')"
                                            :action="() => retry(delivery)"
                                        />
                                    </td>
                                </tr>
                                <tr>
                                    <td :colspan="7" class="px-3 pb-3">
                                        <details class="rounded-md border border-kore-border bg-kore-muted/30 p-3">
                                            <summary class="cursor-pointer text-xs font-medium text-kore-muted-fg">
                                                {{ t('Ver payload y respuesta') }}
                                            </summary>

                                            <p
                                                v-if="delivery.last_error"
                                                class="mt-2 text-sm break-words text-kore-destructive-text"
                                            >
                                                {{ delivery.last_error }}
                                            </p>

                                            <pre
                                                class="mt-2 overflow-x-auto text-xs"
                                            ><code>{{ JSON.stringify(delivery.payload, null, 2) }}</code></pre>
                                        </details>
                                    </td>
                                </tr>
                            </template>
                        </tbody>
                    </table>
                </div>
            </div>
        </KoreCard>
    </div>
</template>
