<!-- El botón principal de una pantalla de acceso. -->
<script setup lang="ts">
import { ArrowRight } from '@lucide/vue';

defineProps<{ processing?: boolean; arrow?: boolean }>();
</script>

<template>
    <button
        type="submit"
        :disabled="processing"
        class="inline-flex w-full cursor-pointer items-center justify-center gap-2 rounded-xl bg-kore-primary px-4 py-2.5 text-sm font-semibold text-kore-primary-fg shadow-lg shadow-kore-primary/25 transition-opacity hover:opacity-90 disabled:opacity-60"
    >
        <slot />
        <ArrowRight v-if="arrow" aria-hidden="true" class="size-4" />
    </button>
</template>
