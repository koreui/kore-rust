<script setup lang="ts">
import type { BadgeColor } from '@/types';

const colors: Record<BadgeColor, string> = {
    neutral: 'text-muted',
    accent: 'text-accent',
    success: 'text-success',
    warning: 'text-warning',
    danger: 'text-danger',
};

const { color = 'neutral' } = defineProps<{ color?: BadgeColor }>();
</script>

<template>
    <span
        class="inline-flex items-center rounded border border-current/30 px-1.5 py-0.5 text-xs font-medium"
        :class="colors[color]"
    >
        <slot />
    </span>
</template>
