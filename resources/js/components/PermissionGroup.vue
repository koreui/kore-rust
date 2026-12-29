<script setup lang="ts">
import { KoreCheckbox } from '@kore-ui/vue';
import { computed } from 'vue';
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
        <!-- El nombre del módulo marca o quita todos los suyos. -->
        <button
            v-if="editable.length > 1"
            type="button"
            class="cursor-pointer text-sm font-semibold hover:underline"
            :title="allChecked ? t('Quitar todos') : t('Marcar todos')"
            @click="emit('toggle', editable, !allChecked)"
        >
            {{ t(module) }}
        </button>
        <p v-else class="text-sm font-semibold">{{ t(module) }}</p>

        <div class="mt-2 grid grid-cols-2 gap-2 md:grid-cols-4">
            <KoreCheckbox
                v-for="{ value, label } in permissions"
                :key="value"
                :label="t(label)"
                :model-value="isChecked(value)"
                :disabled="!isEditable(value)"
                @update:model-value="emit('toggle', [value], $event === true)"
            />
        </div>
    </div>
</template>
