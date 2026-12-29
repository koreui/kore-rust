<script setup lang="ts" generic="Value extends string">
import { onMounted, type SelectHTMLAttributes, useTemplateRef } from 'vue';
import FieldWrapper from '@/components/FieldWrapper.vue';
import { boundValue, type FieldProps, useField } from '@/lib/use-field';

interface Props extends FieldProps, /* @vue-ignore */ SelectHTMLAttributes {
    modelValue?: Value;
    /** Lo que muestra al abrirse, si el valor es del formulario y no de `v-model`. */
    defaultValue?: Value;
}

defineOptions({ inheritAttrs: false });
const props = defineProps<Props>();
const emit = defineEmits<{ 'update:modelValue': [value: Value] }>();

const control = useTemplateRef<HTMLSelectElement>('control');
const { id, attributes } = useField(props, control);

onMounted(() => {
    if (control.value && props.defaultValue !== undefined) {
        control.value.value = props.defaultValue;
    }
});
</script>

<template>
    <FieldWrapper :id="id" :label="label" :error="error" :hint="hint">
        <select
            ref="control"
            v-bind="{ ...attributes, ...$attrs, ...boundValue(modelValue) }"
            @change="emit('update:modelValue', ($event.target as HTMLSelectElement).value as Value)"
        >
            <slot />
        </select>
    </FieldWrapper>
</template>
