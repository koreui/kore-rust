<script setup lang="ts">
import { useFeature } from '@/lib/use-feature';
import type { Feature } from '@/types/generated/Feature';

const { name } = defineProps<{ name: Feature }>();

const enabled = useFeature(name);
</script>

<template>
    <slot v-if="enabled" />
    <slot v-else name="fallback" />
</template>
