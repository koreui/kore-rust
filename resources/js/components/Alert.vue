<script setup lang="ts">
import { CircleAlert, CircleCheck, Info, TriangleAlert } from '@lucide/vue';

const types = {
    info: { icon: Info, color: 'text-accent' },
    success: { icon: CircleCheck, color: 'text-success' },
    warning: { icon: TriangleAlert, color: 'text-warning' },
    danger: { icon: CircleAlert, color: 'text-danger' },
};

const { type = 'info' } = defineProps<{ type?: keyof typeof types; title?: string }>();
</script>

<template>
    <div
        :role="type === 'danger' ? 'alert' : 'status'"
        class="flex gap-3 rounded-md border border-line bg-surface px-4 py-3 text-sm"
    >
        <component
            :is="types[type].icon"
            aria-hidden="true"
            class="mt-0.5 size-4 shrink-0"
            :class="types[type].color"
        />
        <div class="grid gap-0.5">
            <p v-if="title" class="font-medium">{{ title }}</p>
            <div v-if="$slots.default" class="text-muted"><slot /></div>
        </div>
    </div>
</template>
