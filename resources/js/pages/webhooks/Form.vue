<script setup lang="ts">
import { Link, useForm } from '@inertiajs/vue3';
import {
    KoreAlert,
    KoreButton,
    KoreCard,
    KoreCheckboxGroup,
    KoreInput,
    KoreToggle,
    provideKoreErrors,
} from '@kore-ui/vue';
import { Check } from '@lucide/vue';
import PageHeader from '@/components/PageHeader.vue';
import AppLayout from '@/layouts/AppLayout.vue';
import { useT } from '@/lib/t';
import type { Choice } from '@/types';

defineOptions({ layout: AppLayout });

interface Props {
    endpoint: { uuid: string; name: string; url: string; subscribed_events: string[]; active: boolean } | null;
    events: Choice<string>[];
}

const { endpoint } = defineProps<Props>();

const t = useT();
const form = useForm({
    name: endpoint?.name ?? '',
    url: endpoint?.url ?? '',
    events: endpoint?.subscribed_events ?? ([] as string[]),
    active: endpoint?.active ?? true,
});

provideKoreErrors(() => form.errors);

function submit() {
    if (endpoint) {
        form.put(`/webhooks/${endpoint.uuid}`);
    } else {
        form.post('/webhooks');
    }
}
</script>

<template>
    <PageHeader :title="endpoint ? t('Editar endpoint') : t('Nuevo endpoint')" />

    <form @submit.prevent="submit">
        <KoreCard :title="endpoint ? t('Editar endpoint') : t('Crear endpoint')" title-as="h2">
            <div class="space-y-6">
                <KoreInput
                    v-model="form.name"
                    name="name"
                    :label="t('Nombre')"
                    :hint="t('Cómo se llama esta integración en la lista. No viaja en el webhook.')"
                    autocomplete="off"
                    required
                />

                <KoreInput
                    v-model="form.url"
                    name="url"
                    type="url"
                    :label="t('URL de destino')"
                    :hint="
                        t(
                            'Dónde se hace el POST. Tiene que ser https salvo en local: la firma protege la integridad, no la confidencialidad.',
                        )
                    "
                    autocomplete="off"
                    required
                />

                <div class="space-y-2">
                    <span id="events-label" class="text-sm font-medium">{{ t('Eventos') }}</span>
                    <p id="events-hint" class="text-sm text-kore-muted-fg">
                        {{ t('Qué se le manda a este endpoint. El catálogo vive en src/config/webhooks.rs.') }}
                    </p>
                    <KoreCheckboxGroup
                        v-model="form.events"
                        name="events"
                        aria-labelledby="events-label"
                        aria-describedby="events-hint"
                        :options="
                            events.map(({ value, label }) => ({
                                value,
                                label: value === '*' ? t(label) : `${value} — ${t(label)}`,
                            }))
                        "
                        class="rounded-md border border-kore-border p-4"
                    />
                </div>

                <KoreToggle
                    v-model="form.active"
                    name="active"
                    :label="t('Activo')"
                    :description="
                        t('Un endpoint apagado no acumula cola: al volver a encenderlo no recibirá lo que se perdió.')
                    "
                />

                <KoreAlert
                    v-if="!endpoint"
                    type="info"
                    title-as="p"
                    :title="t('El secreto se genera solo')"
                    :description="
                        t('Al guardar verás la clave con la que se firman las entregas. Se muestra una sola vez.')
                    "
                />
            </div>

            <template #footer>
                <div class="flex justify-end gap-2">
                    <KoreButton
                        :as="Link"
                        :href="endpoint ? `/webhooks/${endpoint.uuid}` : '/webhooks'"
                        variant="ghost"
                        :label="t('Cancelar')"
                    />
                    <KoreButton type="submit" :icon="Check" :label="t('Guardar')" :loading="form.processing" />
                </div>
            </template>
        </KoreCard>
    </form>
</template>
