<script setup lang="ts">
defineProps<{ id: string; label: string; error?: string; hint?: string }>();
</script>

<template>
    <div class="grid gap-1.5">
        <label :for="id" class="text-sm font-medium">{{ label }}</label>
        <slot />
        <p v-if="error ?? hint" :id="`${id}-note`" class="text-sm" :class="error ? 'text-danger' : 'text-muted'">
            {{ error ?? hint }}
        </p>
    </div>
</template>
