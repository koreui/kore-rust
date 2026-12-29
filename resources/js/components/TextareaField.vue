<script setup lang="ts">
import { type TextareaHTMLAttributes, useTemplateRef } from 'vue';
import FieldWrapper from '@/components/FieldWrapper.vue';
import { boundValue, type FieldProps, useField } from '@/lib/use-field';

interface Props extends FieldProps, /* @vue-ignore */ TextareaHTMLAttributes {
    modelValue?: string;
}

defineOptions({ inheritAttrs: false });
const props = defineProps<Props>();
const emit = defineEmits<{ 'update:modelValue': [value: string] }>();

const { id, attributes } = useField(props, useTemplateRef<HTMLTextAreaElement>('control'));
</script>

<template>
    <FieldWrapper :id="id" :label="label" :error="error" :hint="hint">
        <textarea
            ref="control"
            v-bind="{ rows: 4, ...attributes, ...$attrs, ...boundValue(modelValue) }"
            @input="emit('update:modelValue', ($event.target as HTMLTextAreaElement).value)"
        />
    </FieldWrapper>
</template>
