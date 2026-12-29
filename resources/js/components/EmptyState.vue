<script setup lang="ts">
defineProps<{ title: string }>();
</script>

<template>
    <div class="grid justify-items-start gap-3 rounded-lg border border-dashed border-line px-5 py-8">
        <p class="font-medium">{{ title }}</p>
        <div v-if="$slots.default" class="text-sm text-muted"><slot /></div>
    </div>
</template>
