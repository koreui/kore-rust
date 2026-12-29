<script setup lang="ts">
import { computed } from 'vue';

const { name } = defineProps<{ name: string; src?: string | null }>();

const initials = computed(() =>
    name
        .split(/\s+/)
        .slice(0, 2)
        .map((word) => word.charAt(0).toUpperCase())
        .join(''),
);
</script>

<template>
    <!-- Sin `max-w-none`, en una celda que se ajusta a su contenido la imagen encoge hasta desaparecer. -->
    <img v-if="src" :src="src" alt="" class="size-9 max-w-none shrink-0 rounded-full object-cover" />
    <span
        v-else
        aria-hidden="true"
        class="inline-flex size-9 shrink-0 items-center justify-center rounded-full bg-line text-xs font-semibold"
    >
        {{ initials }}
    </span>
</template>
