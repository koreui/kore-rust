<script setup lang="ts">
import { router, useForm } from '@inertiajs/vue3';
import { KoreButton, KoreCard, KoreInput, KoreTextarea, KoreToggle, provideKoreErrors } from '@kore-ui/vue';
import { visitAsync } from '@kore-ui/vue/inertia';
import { RotateCcw } from '@lucide/vue';
import PageHeader from '@/components/PageHeader.vue';
import AppLayout from '@/layouts/AppLayout.vue';
import { useT } from '@/lib/t';
import type { SettingKind } from '@/types/generated/SettingKind';

defineOptions({ layout: AppLayout });

type SettingValue = string | number | boolean | null;

interface Field {
    key: string;
    label: string;
    kind: SettingKind;
    required: boolean;
}

interface Props {
    fields: Field[];
    values: Record<string, SettingValue>;
}

const inputTypes = { string: 'text', email: 'email', int: 'number' };

const { values } = defineProps<Props>();

const t = useT();
const form = useForm({ values });

provideKoreErrors(() => form.errors);

function reset(key: string) {
    return visitAsync((visit) =>
        router.delete(`/settings/${key}`, {
            preserveScroll: true,
            ...visit,
            onSuccess: (page) => {
                form.values[key] = (page.props as unknown as Props).values[key];
                visit.onSuccess();
            },
        }),
    );
}
</script>

<template>
    <PageHeader :title="t('Ajustes')" />

    <form @submit.prevent="form.put('/settings', { preserveScroll: true })">
        <KoreCard title-as="h2" :title="t('Ajustes de la instalación')">
            <div class="space-y-6">
                <div v-for="{ key, label, kind, required } in fields" :key="key" class="flex items-end gap-3">
                    <div class="min-w-0 flex-1">
                        <KoreToggle
                            v-if="kind === 'bool'"
                            :name="key"
                            :label="t(label)"
                            :model-value="form.values[key] === true"
                            @update:model-value="form.values[key] = $event === true"
                        />
                        <KoreTextarea
                            v-else-if="kind === 'text'"
                            :name="key"
                            :label="t(label)"
                            :required="required"
                            :model-value="String(form.values[key] ?? '')"
                            @update:model-value="form.values[key] = $event ?? ''"
                        />
                        <KoreInput
                            v-else
                            :name="key"
                            :label="t(label)"
                            :type="inputTypes[kind]"
                            :required="required"
                            :model-value="String(form.values[key] ?? '')"
                            @update:model-value="form.values[key] = $event ?? ''"
                        />
                    </div>

                    <KoreButton
                        variant="ghost"
                        color="secondary"
                        size="sm"
                        :icon="RotateCcw"
                        :label="t('Restablecer')"
                        :aria-label="`${t('Restablecer')}: ${t(label)}`"
                        :disabled="form.processing"
                        :action="() => reset(key)"
                    />
                </div>
            </div>

            <template #footer>
                <div class="flex justify-end">
                    <KoreButton type="submit" :label="t('Guardar')" :loading="form.processing" />
                </div>
            </template>
        </KoreCard>
    </form>
</template>
