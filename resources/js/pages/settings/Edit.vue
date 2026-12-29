<script setup lang="ts">
import { router, useForm } from '@inertiajs/vue3';
import { RotateCcw } from '@lucide/vue';
import { computed } from 'vue';
import Button from '@/components/Button.vue';
import Card from '@/components/Card.vue';
import CheckboxField from '@/components/CheckboxField.vue';
import TextareaField from '@/components/TextareaField.vue';
import TextField from '@/components/TextField.vue';
import AppLayout from '@/layouts/AppLayout.vue';
import { useT } from '@/lib/t';
import type { SettingKind } from '@/types/generated/SettingKind';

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
const errors = computed<Record<string, string | undefined>>(() => form.errors);

function reset(key: string) {
    router.delete(`/settings/${key}`, {
        preserveScroll: true,
        onSuccess: ({ props }) => {
            form.values[key] = (props as unknown as Props).values[key];
        },
    });
}
</script>

<template>
    <AppLayout :title="t('Ajustes')">
        <form class="max-w-2xl" @submit.prevent="form.put('/settings', { preserveScroll: true })">
            <Card :title="t('Ajustes de la instalación')">
                <div
                    v-for="{ key, label, kind, required } in fields"
                    :key="key"
                    class="grid grid-cols-[1fr_auto] items-start gap-2"
                >
                    <CheckboxField
                        v-if="kind === 'bool'"
                        :label="t(label)"
                        :error="errors[key]"
                        :model-value="form.values[key] === true"
                        @update:model-value="form.values[key] = $event"
                    />
                    <TextareaField
                        v-else-if="kind === 'text'"
                        :label="t(label)"
                        :error="errors[key]"
                        :required="required"
                        :model-value="String(form.values[key] ?? '')"
                        @update:model-value="form.values[key] = $event"
                    />
                    <TextField
                        v-else
                        :label="t(label)"
                        :error="errors[key]"
                        :type="inputTypes[kind]"
                        :required="required"
                        :model-value="String(form.values[key] ?? '')"
                        @update:model-value="form.values[key] = $event"
                    />
                    <div :class="{ 'pt-6.5': kind !== 'bool' }">
                        <Button
                            variant="secondary"
                            :aria-label="`${t('Restablecer')}: ${t(label)}`"
                            :title="t('Restablecer')"
                            :disabled="form.processing"
                            @click="reset(key)"
                        >
                            <RotateCcw aria-hidden="true" class="size-4" />
                        </Button>
                    </div>
                </div>

                <div class="flex justify-end">
                    <Button type="submit" :disabled="form.processing">{{ t('Guardar') }}</Button>
                </div>
            </Card>
        </form>
    </AppLayout>
</template>
