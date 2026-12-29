<script setup lang="ts">
import { Head } from '@inertiajs/vue3';
import { useT } from '@/lib/t';

defineProps<{ tenant: { id: string; name: string } }>();

const t = useT();
</script>

<template>
    <main class="mx-auto grid max-w-xl gap-2 px-4 py-16">
        <Head :title="tenant.name" />
        <h1 class="text-2xl font-semibold">{{ tenant.name }}</h1>
        <p class="text-sm text-muted">{{ t('Identificador') }}: <span class="font-mono">{{ tenant.id }}</span></p>
    </main>
</template>
