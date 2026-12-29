<script setup lang="ts">
import { Link, useForm } from '@inertiajs/vue3';
import { computed } from 'vue';
import Alert from '@/components/Alert.vue';
import Button from '@/components/Button.vue';
import CheckboxField from '@/components/CheckboxField.vue';
import TextField from '@/components/TextField.vue';
import AppLayout from '@/layouts/AppLayout.vue';
import { buttonClass } from '@/lib/button';
import { useT } from '@/lib/t';
import type { Choice } from '@/types';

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
const eventsError = computed(() => Object.entries(form.errors).find(([field]) => field.startsWith('events'))?.[1]);

function submit() {
    if (endpoint) {
        form.put(`/webhooks/${endpoint.uuid}`);
    } else {
        form.post('/webhooks');
    }
}

function toggle(name: string, checked: boolean) {
    form.events = checked ? [...form.events, name] : form.events.filter((value) => value !== name);
}
</script>

<template>
    <AppLayout :title="endpoint ? t('Editar endpoint') : t('Crear endpoint')">
        <form class="grid max-w-xl gap-5" @submit.prevent="submit">
            <TextField
                v-model="form.name"
                :label="t('Nombre')"
                autocomplete="off"
                required
                :hint="t('Cómo se llama esta integración en la lista. No viaja en el webhook.')"
                :error="form.errors.name"
            />
            <TextField
                v-model="form.url"
                :label="t('URL de destino')"
                type="url"
                autocomplete="off"
                required
                :hint="
                    t(
                        'Dónde se hace el POST. Tiene que ser https salvo en local: la firma protege la integridad, no la confidencialidad.',
                    )
                "
                :error="form.errors.url"
            />

            <fieldset class="grid gap-1" :aria-describedby="eventsError ? 'events-error' : undefined">
                <legend class="mb-1 text-sm font-medium">{{ t('Eventos') }}</legend>
                <CheckboxField
                    v-for="{ value, label } in events"
                    :key="value"
                    :label="value === '*' ? t(label) : `${value} — ${t(label)}`"
                    :model-value="form.events.includes(value)"
                    @update:model-value="toggle(value, $event)"
                />
                <p v-if="eventsError" id="events-error" class="text-sm text-danger">{{ eventsError }}</p>
            </fieldset>

            <CheckboxField
                v-model="form.active"
                :label="t('Activo')"
                :hint="t('Un endpoint apagado no acumula cola: al volver a encenderlo no recibirá lo que se perdió.')"
                :error="form.errors.active"
            />

            <Alert v-if="!endpoint" :title="t('El secreto se genera solo')">
                {{ t('Al guardar verás la clave con la que se firman las entregas. Se muestra una sola vez.') }}
            </Alert>

            <div class="flex gap-3">
                <Button type="submit" :disabled="form.processing">{{ t('Guardar') }}</Button>
                <Link :href="endpoint ? `/webhooks/${endpoint.uuid}` : '/webhooks'" :class="buttonClass('secondary')">
                    {{ t('Cancelar') }}
                </Link>
            </div>
        </form>
    </AppLayout>
</template>
