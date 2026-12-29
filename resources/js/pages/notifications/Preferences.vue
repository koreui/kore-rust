<script setup lang="ts">
import { Link, useForm } from '@inertiajs/vue3';
import { computed } from 'vue';
import Alert from '@/components/Alert.vue';
import Button from '@/components/Button.vue';
import Card from '@/components/Card.vue';
import CheckboxField from '@/components/CheckboxField.vue';
import AppLayout from '@/layouts/AppLayout.vue';
import { buttonClass } from '@/lib/button';
import { useT } from '@/lib/t';
import type { NotificationCategory } from '@/types/generated/NotificationCategory';

interface Preference {
    category: NotificationCategory;
    label: string;
    in_app: boolean;
    mail: boolean;
    push: boolean;
}

const { preferences, push_available } = defineProps<{ preferences: Preference[]; push_available: boolean }>();

const t = useT();
const form = useForm({ preferences });

const channels = computed(() => [
    { channel: 'in_app' as const, label: t('En la bandeja') },
    { channel: 'mail' as const, label: t('Correo') },
    ...(push_available ? [{ channel: 'push' as const, label: t('Push') }] : []),
]);
</script>

<template>
    <AppLayout :title="t('Preferencias de notificación')">
        <template #actions>
            <Link href="/notifications" :class="buttonClass('secondary')">{{ t('Volver a la bandeja') }}</Link>
        </template>

        <form @submit.prevent="form.put('/notifications/preferences', { preserveScroll: true })">
            <Card :title="t('Canales')" :description="t('Elige de qué te avisamos y por dónde.')">
                <fieldset
                    v-for="preference in form.preferences"
                    :key="preference.category"
                    class="rounded-md border border-line px-4 pb-2"
                >
                    <legend class="px-1 text-sm font-medium">{{ preference.label }}</legend>
                    <div class="grid gap-x-4 sm:grid-cols-3">
                        <CheckboxField
                            v-for="{ channel, label } in channels"
                            :key="channel"
                            v-model="preference[channel]"
                            :label="label"
                        />
                    </div>
                </fieldset>

                <Alert v-if="!push_available" :title="t('Canales disponibles')">
                    {{
                        t(
                            'Los avisos llegan a tu bandeja y, si lo pides, por correo. Las notificaciones push necesitan el módulo de dispositivos.',
                        )
                    }}
                </Alert>

                <div class="flex justify-end">
                    <Button type="submit" :disabled="form.processing">{{ t('Guardar preferencias') }}</Button>
                </div>
            </Card>
        </form>
    </AppLayout>
</template>
