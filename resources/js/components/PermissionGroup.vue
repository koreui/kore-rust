<script setup lang="ts">
import { computed } from 'vue';
import CheckboxField from '@/components/CheckboxField.vue';
import { useT } from '@/lib/t';
import type { Choice, Permission } from '@/types';

/** Los permisos de un módulo, en la ficha de un usuario. */
interface Props {
    module: string;
    permissions: Choice<Permission>[];
    isChecked: (permission: Permission) => boolean;
    isEditable: (permission: Permission) => boolean;
}

const { permissions, isChecked, isEditable } = defineProps<Props>();
const emit = defineEmits<{ toggle: [permissions: Permission[], checked: boolean] }>();

const t = useT();
const editable = computed(() => permissions.map(({ value }) => value).filter((value) => isEditable(value)));
const allChecked = computed(() => editable.value.every((value) => isChecked(value)));
</script>

<template>
    <div role="group" :aria-label="t(module)" class="p-4">
        <div class="flex min-h-6 items-center justify-between gap-3 text-sm">
            <p class="font-semibold">{{ t(module) }}</p>
            <button
                v-if="editable.length > 1"
                type="button"
                class="cursor-pointer text-accent underline"
                @click="emit('toggle', editable, !allChecked)"
            >
                {{ allChecked ? t('Quitar todos') : t('Marcar todos') }}
            </button>
        </div>
        <div class="mt-1 grid gap-x-4 sm:grid-cols-2">
            <CheckboxField
                v-for="{ value, label } in permissions"
                :key="value"
                :label="t(label)"
                :model-value="isChecked(value)"
                :disabled="!isEditable(value)"
                @update:model-value="emit('toggle', [value], $event)"
            />
        </div>
    </div>
</template>
