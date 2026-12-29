<script setup lang="ts" generic="Column extends string">
import { Columns3 } from '@lucide/vue';
import { buttonClass } from '@/lib/button';
import { useT } from '@/lib/t';

/** `shown` y `toggle` son los de `useColumns`. */
defineProps<{
    columns: { column: Column; label: string }[];
    shown: (column: Column) => boolean;
    toggle: (column: Column) => void;
}>();

const t = useT();
</script>

<template>
    <details class="relative justify-self-end">
        <summary :class="buttonClass('secondary')" class="list-none gap-2">
            <Columns3 aria-hidden="true" class="size-4" />
            {{ t('Columnas') }}
        </summary>

        <fieldset
            class="absolute right-0 z-10 mt-1 grid min-w-48 gap-1 rounded-md border border-line bg-surface p-2 text-sm shadow-lg"
        >
            <legend class="sr-only">{{ t('Columnas') }}</legend>
            <label
                v-for="{ column, label } in columns"
                :key="column"
                class="flex min-h-9 cursor-pointer items-center gap-2 rounded px-2 hover:bg-line"
            >
                <input type="checkbox" :checked="shown(column)" @change="toggle(column)" />
                {{ label }}
            </label>
        </fieldset>
    </details>
</template>
