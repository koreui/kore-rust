<script setup lang="ts">
import { Eye, EyeOff } from '@lucide/vue';
import { ref, useTemplateRef } from 'vue';
import FieldWrapper from '@/components/FieldWrapper.vue';
import { type FieldProps, type InputAttributes, useField } from '@/lib/use-field';
import { useT } from '@/lib/t';

/** Va siempre dentro de un `Form`, que lee el valor al enviar y lo vacía si falla. */
interface Props extends FieldProps, /* @vue-ignore */ InputAttributes {}

defineOptions({ inheritAttrs: false });
const props = defineProps<Props>();

const t = useT();
const visible = ref(false);
const { id, attributes } = useField(props, useTemplateRef<HTMLInputElement>('control'));
</script>

<template>
    <FieldWrapper :id="id" :label="label" :error="error" :hint="hint">
        <div class="relative">
            <input ref="control" v-bind="{ ...attributes, ...$attrs }" :type="visible ? 'text' : 'password'" />
            <button
                type="button"
                :aria-label="visible ? t('Ocultar') : t('Mostrar')"
                class="absolute inset-y-0 right-0 inline-flex w-10 cursor-pointer items-center justify-center text-muted hover:text-ink"
                @click="visible = !visible"
            >
                <component :is="visible ? EyeOff : Eye" aria-hidden="true" class="size-4" />
            </button>
        </div>
    </FieldWrapper>
</template>
