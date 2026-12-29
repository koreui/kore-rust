<script setup lang="ts">
import { Head } from '@inertiajs/vue3';
import { KoreCard } from '@kore-ui/vue';
import { useT } from '@/lib/t';

defineProps<{ tenant: { id: string; name: string } }>();

const t = useT();
</script>

<template>
    <Head :title="tenant.name" />

    <main class="mx-auto max-w-xl px-4 py-16 sm:px-6">
        <KoreCard>
            <h1 class="text-2xl font-bold tracking-tight break-words">{{ tenant.name }}</h1>
            <p class="mt-2 text-sm break-words text-kore-muted-fg">
                {{ t('Identificador') }}: <span class="font-mono">{{ tenant.id }}</span>
            </p>
        </KoreCard>
    </main>
</template>
