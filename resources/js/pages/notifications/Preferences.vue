<script setup lang="ts">
import { Link, useForm } from '@inertiajs/vue3';
import { KoreAlert, KoreButton, KoreCard, KoreToggle, provideKoreErrors } from '@kore-ui/vue';
import { ArrowLeft, Check } from '@lucide/vue';
import { computed } from 'vue';
import PageHeader from '@/components/PageHeader.vue';
import AppLayout from '@/layouts/AppLayout.vue';
import { useT } from '@/lib/t';
import type { NotificationCategory } from '@/types/generated/NotificationCategory';

defineOptions({ layout: AppLayout });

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

provideKoreErrors(() => form.errors);

const channels = computed(() => [
    { channel: 'in_app' as const, label: t('En la bandeja') },
    { channel: 'mail' as const, label: t('Correo') },
    ...(push_available ? [{ channel: 'push' as const, label: t('Push') }] : []),
]);
</script>

<template>
    <PageHeader :title="t('Preferencias de notificación')">
        <KoreButton
            :as="Link"
            href="/notifications"
            :label="t('Volver a la bandeja')"
            :icon="ArrowLeft"
            variant="ghost"
        />
    </PageHeader>

    <form @submit.prevent="form.put('/notifications/preferences', { preserveScroll: true })">
        <KoreCard
            title-as="h2"
            :title="t('Preferencias de notificación')"
            :subtitle="t('Elige de qué te avisamos y por dónde.')"
        >
            <div class="space-y-4">
                <fieldset
                    v-for="(preference, index) in form.preferences"
                    :key="preference.category"
                    class="rounded-kore-lg border border-kore-border p-4"
                >
                    <legend class="px-1 font-medium text-kore-fg">{{ preference.label }}</legend>
                    <div class="grid grid-cols-1 gap-3 sm:grid-cols-3">
                        <KoreToggle
                            v-for="{ channel, label } in channels"
                            :key="channel"
                            v-model="preference[channel]"
                            :name="`preferences.${index}.${channel}`"
                            :label="label"
                        />
                    </div>
                </fieldset>

                <KoreAlert v-if="!push_available" type="info" title-as="h3" :title="t('Canales disponibles')">
                    {{
                        t(
                            'Los avisos llegan a tu bandeja y, si lo pides, por correo. Las notificaciones push necesitan el módulo de dispositivos.',
                        )
                    }}
                </KoreAlert>
            </div>

            <template #footer>
                <div class="flex justify-end">
                    <KoreButton
                        type="submit"
                        :icon="Check"
                        :label="t('Guardar preferencias')"
                        :loading="form.processing"
                    />
                </div>
            </template>
        </KoreCard>
    </form>
</template>
