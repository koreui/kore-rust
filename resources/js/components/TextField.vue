<script setup lang="ts">
import { useTemplateRef } from 'vue';
import FieldWrapper from '@/components/FieldWrapper.vue';
import { boundValue, type FieldProps, type InputAttributes, useField } from '@/lib/use-field';

interface Props extends FieldProps, /* @vue-ignore */ InputAttributes {
    modelValue?: string | number;
    /** Lo que muestra al abrirse, si el valor es del formulario y no de `v-model`. */
    defaultValue?: string;
}

defineOptions({ inheritAttrs: false });
const props = defineProps<Props>();
const emit = defineEmits<{ 'update:modelValue': [value: string] }>();

const { id, attributes } = useField(props, useTemplateRef<HTMLInputElement>('control'));
</script>

<template>
    <FieldWrapper :id="id" :label="label" :error="error" :hint="hint">
        <input
            ref="control"
            v-bind="{ ...attributes, ...$attrs, defaultValue, ...boundValue(modelValue) }"
            @input="emit('update:modelValue', ($event.target as HTMLInputElement).value)"
        />
    </FieldWrapper>
</template>
