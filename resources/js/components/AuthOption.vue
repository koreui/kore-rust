<!-- Otra forma de entrar: un botón, o un enlace si se le pasa `as`. -->
<script setup lang="ts">
import type { Component } from 'vue';

const { as = 'button' } = defineProps<{ as?: string | Component }>();
</script>

<template>
    <component
        :is="as"
        :type="as === 'button' ? 'button' : undefined"
        class="flex w-full cursor-pointer items-center justify-center gap-2 rounded-xl border border-kore-border bg-kore-bg px-4 py-2.5 text-sm font-medium transition-colors hover:bg-kore-muted disabled:opacity-50"
    >
        <slot />
    </component>
</template>
