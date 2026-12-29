<script setup lang="ts">
const { modelValue } = defineProps<{ label: string; modelValue: boolean; disabled?: boolean }>();
const emit = defineEmits<{ 'update:modelValue': [checked: boolean] }>();
</script>

<template>
    <button
        type="button"
        role="switch"
        :aria-checked="modelValue"
        :aria-label="label"
        :disabled="disabled"
        class="inline-flex h-6 w-11 shrink-0 cursor-pointer items-center rounded-full border border-line bg-line p-0.5 disabled:cursor-default disabled:opacity-60 aria-checked:border-accent aria-checked:bg-accent"
        @click="emit('update:modelValue', !modelValue)"
    >
        <span class="size-4.5 rounded-full bg-surface transition-transform" :class="{ 'translate-x-5': modelValue }" />
    </button>
</template>
