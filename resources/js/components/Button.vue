<script setup lang="ts">
import type { ButtonHTMLAttributes } from 'vue';
import { buttonClass, type ButtonVariant } from '@/lib/button';

interface Props extends /* @vue-ignore */ ButtonHTMLAttributes {
    variant?: ButtonVariant;
    type?: 'button' | 'submit' | 'reset';
}

const { variant = 'primary', type = 'button' } = defineProps<Props>();
</script>

<template>
    <button :type="type" :class="buttonClass(variant)"><slot /></button>
</template>
