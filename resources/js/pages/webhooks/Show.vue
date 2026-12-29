<script setup lang="ts">
import { Link, router } from '@inertiajs/vue3';
import { computed, ref } from 'vue';
import Alert from '@/components/Alert.vue';
import Badge from '@/components/Badge.vue';
import Button from '@/components/Button.vue';
import Card from '@/components/Card.vue';
import ConfirmDialog from '@/components/ConfirmDialog.vue';
import CopyButton from '@/components/CopyButton.vue';
import EmptyState from '@/components/EmptyState.vue';
import SelectField from '@/components/SelectField.vue';
import AppLayout from '@/layouts/AppLayout.vue';
import { buttonClass } from '@/lib/button';
import { useDateTime } from '@/lib/dates';
import { useT } from '@/lib/t';
import type { BadgeColor, Choice } from '@/types';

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

const colors: Record<DeliveryStatus, BadgeColor> = {
    pending: 'neutral',
    failed: 'warning',
    delivered: 'success',
    exhausted: 'danger',
};

const { endpoint } = defineProps<Props>();

const t = useT();
const dateTime = useDateTime();
const rotating = ref(false);
const path = computed(() => `/webhooks/${endpoint.uuid}`);
const events = computed(() =>
    endpoint.subscribed_events.includes('*') ? [t('Todos los eventos')] : endpoint.subscribed_events,
);
const headings = computed(() => [
    t('Evento'),
    t('Estado'),
    t('Intentos'),
    t('Respuesta'),
    t('Creada'),
    t('Siguiente intento'),
]);

function filter(status: DeliveryStatus | '') {
    router.get(path.value, status ? { status } : {}, { preserveScroll: true, preserveState: true });
}

function retry(delivery: Delivery) {
    router.post(`${path.value}/deliveries/${delivery.uuid}/retry`, {}, { preserveScroll: true });
}
</script>

<template>
    <AppLayout :title="endpoint.name">
        <template #actions>
            <div class="flex flex-wrap gap-2">
                <Link href="/webhooks" :class="buttonClass('secondary')">{{ t('Volver al listado') }}</Link>
                <Link :href="`${path}/edit`" :class="buttonClass('secondary')">{{ t('Editar') }}</Link>
                <Button variant="danger" @click="rotating = true">{{ t('Rotar secreto') }}</Button>
            </div>
        </template>

        <Card v-if="secret" :title="t('Secreto de firma')">
            <Alert type="warning" :title="t('Cópialo ahora')">
                {{
                    t(
                        'No se vuelve a mostrar. Es la clave con la que el receptor verifica la cabecera X-Kore-Signature.',
                    )
                }}
            </Alert>
            <div class="flex flex-wrap items-center gap-3">
                <code class="min-w-0 text-sm break-all">{{ secret }}</code>
                <CopyButton :value="secret" />
            </div>
        </Card>

        <Card>
            <div class="flex flex-wrap gap-2">
                <Badge :color="endpoint.active ? 'success' : 'neutral'">
                    {{ endpoint.active ? t('Activo') : t('Inactivo') }}
                </Badge>
                <Badge v-for="event in events" :key="event" color="accent">{{ event }}</Badge>
            </div>
            <dl class="grid gap-3 text-sm sm:grid-cols-2">
                <div class="sm:col-span-2">
                    <dt class="text-muted">{{ t('URL de destino') }}</dt>
                    <dd class="break-all">{{ endpoint.url }}</dd>
                </div>
                <div>
                    <dt class="text-muted">{{ t('Identificador público') }}</dt>
                    <dd class="font-mono break-all">{{ endpoint.uuid }}</dd>
                </div>
                <div>
                    <dt class="text-muted">{{ t('Creado') }}</dt>
                    <dd>{{ dateTime(endpoint.created_at) }}</dd>
                </div>
            </dl>
            <div class="flex flex-wrap gap-2">
                <Badge v-for="{ status, label, count } in summary" :key="status" :color="colors[status]">
                    {{ t(label) }}: {{ count }}
                </Badge>
            </div>
        </Card>

        <Card
            :title="t('Últimas entregas')"
            :description="t('Las 50 más recientes. Lo que ya no está aquí se lo llevó webhooks:prune.')"
        >
            <template #actions>
                <SelectField :label="t('Estado')" :model-value="filters.status ?? ''" @update:model-value="filter">
                    <option value="">{{ t('Todos los estados') }}</option>
                    <option v-for="{ value, label } in statuses" :key="value" :value="value">{{ t(label) }}</option>
                </SelectField>
            </template>

            <EmptyState v-if="deliveries.length === 0" :title="t('Sin entregas')">
                {{
                    filters.status
                        ? t('Ninguna entrega está en ese estado.')
                        : t('Todavía no se ha publicado ningún evento para este endpoint.')
                }}
            </EmptyState>
            <div v-else class="relative overflow-x-auto">
                <table class="w-full text-left text-sm">
                    <caption class="sr-only">
                        {{ t('Entregas del endpoint') }}
                    </caption>
                    <thead class="border-b border-line text-muted">
                        <tr>
                            <th v-for="heading in headings" :key="heading" scope="col" class="px-3 py-2 font-medium">
                                {{ heading }}
                            </th>
                            <th scope="col" class="px-3 py-2">
                                <span class="sr-only">{{ t('Acciones') }}</span>
                            </th>
                        </tr>
                    </thead>
                    <tbody>
                        <template v-for="delivery in deliveries" :key="delivery.uuid">
                            <tr>
                                <td class="px-3 py-2">
                                    <span class="block font-medium">{{ delivery.event }}</span>
                                    <span class="font-mono text-xs text-muted">{{ delivery.uuid }}</span>
                                </td>
                                <td class="px-3 py-2">
                                    <Badge :color="colors[delivery.status]">{{ t(delivery.status_label) }}</Badge>
                                </td>
                                <td class="px-3 py-2">{{ delivery.attempts }}</td>
                                <td class="px-3 py-2">{{ delivery.response_status ?? '—' }}</td>
                                <td class="px-3 py-2 whitespace-nowrap">{{ dateTime(delivery.created_at) }}</td>
                                <td class="px-3 py-2 whitespace-nowrap">{{ dateTime(delivery.next_attempt_at) }}</td>
                                <td class="px-3 py-2 text-right">
                                    <Button v-if="delivery.retryable" variant="secondary" @click="retry(delivery)">
                                        {{ t('Reintentar') }}
                                    </Button>
                                </td>
                            </tr>
                            <tr class="border-b border-line last:border-0">
                                <td :colspan="7" class="px-3 pb-3">
                                    <details>
                                        <summary class="cursor-pointer text-xs text-muted">
                                            {{ t('Ver payload y respuesta') }}
                                        </summary>
                                        <p v-if="delivery.last_error" class="mt-2 text-sm break-words text-danger">
                                            {{ delivery.last_error }}
                                        </p>
                                        <pre
                                            class="mt-2 overflow-x-auto rounded-md bg-canvas p-3 text-xs"
                                            v-text="JSON.stringify(delivery.payload, null, 2)"
                                        />
                                    </details>
                                </td>
                            </tr>
                        </template>
                    </tbody>
                </table>
            </div>
        </Card>

        <ConfirmDialog
            :open="rotating"
            :title="t('¿Rotar el secreto?')"
            :description="
                t(
                    'La clave actual deja de servir en el acto: el receptor rechazará las entregas hasta que tenga la nueva.',
                )
            "
            :confirm-label="t('Rotar secreto')"
            @confirm="router.post(`${path}/secret`)"
            @close="rotating = false"
        />
    </AppLayout>
</template>
