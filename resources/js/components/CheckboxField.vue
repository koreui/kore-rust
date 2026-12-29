<script setup lang="ts">
import { useId } from 'vue';
import type { InputAttributes } from '@/lib/use-field';

interface Props extends /* @vue-ignore */ InputAttributes {
    label: string;
    error?: string;
    hint?: string;
    modelValue?: boolean;
}

defineOptions({ inheritAttrs: false });
// Sin este valor, Vue convierte en `false` el que no se pasa, y la casilla dejaría de ser del formulario...
withDefaults(defineProps<Props>(), { modelValue: undefined });
const emit = defineEmits<{ 'update:modelValue': [checked: boolean] }>();

const id = useId();
</script>

<template>
    <div>
        <label class="flex min-h-10 items-center gap-2 text-sm">
            <input
                type="checkbox"
                class="size-4 accent-accent"
                :aria-describedby="(error ?? hint) ? `${id}-note` : undefined"
                v-bind="modelValue === undefined ? $attrs : { ...$attrs, checked: modelValue }"
                @change="emit('update:modelValue', ($event.target as HTMLInputElement).checked)"
            />
            <span>{{ label }}</span>
        </label>
        <p v-if="error ?? hint" :id="`${id}-note`" class="text-sm" :class="error ? 'text-danger' : 'text-muted'">
            {{ error ?? hint }}
        </p>
    </div>
</template>
