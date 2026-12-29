<script setup lang="ts">
import { Link } from '@inertiajs/vue3';

defineProps<{ name: string; href: string; labelClass?: string }>();
</script>

<template>
    <Link :href="href" class="flex items-center gap-2.5" :aria-label="name">
        <span
            aria-hidden="true"
            class="flex size-8 shrink-0 items-center justify-center rounded-lg bg-kore-primary text-sm font-bold text-kore-primary-fg"
        >
            {{ name.charAt(0).toUpperCase() }}
        </span>
        <span class="truncate text-lg font-bold tracking-tight" :class="labelClass">{{ name }}</span>
    </Link>
</template>
