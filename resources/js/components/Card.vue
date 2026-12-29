<script setup lang="ts">
defineProps<{ title?: string; description?: string }>();
</script>

<template>
    <section class="grid gap-4 rounded-lg border border-line bg-surface p-5">
        <div v-if="title" class="flex flex-wrap items-start justify-between gap-3">
            <div>
                <h2 class="font-semibold">{{ title }}</h2>
                <p v-if="description" class="mt-1 text-sm text-muted">{{ description }}</p>
            </div>
            <slot name="actions" />
        </div>
        <slot />
    </section>
</template>
