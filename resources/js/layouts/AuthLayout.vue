<script setup lang="ts">
import { Head, Link, usePage } from '@inertiajs/vue3';
import Alert from '@/components/Alert.vue';
import ThemeSwitch from '@/components/ThemeSwitch.vue';

defineProps<{ title: string; description?: string }>();

const page = usePage();
</script>

<template>
    <Head :title="title" />

    <header class="fixed inset-x-0 top-0 flex items-center justify-between gap-4 bg-canvas px-4 py-3">
        <Link href="/" class="font-semibold">{{ page.props.name }}</Link>
        <ThemeSwitch />
    </header>

    <main class="mx-auto grid min-h-screen max-w-sm content-center gap-6 px-4 py-20">
        <div class="grid gap-1">
            <h1 class="text-2xl font-semibold text-balance">{{ title }}</h1>
            <p v-if="description" class="text-sm text-muted">{{ description }}</p>
        </div>

        <Alert v-if="page.props.status" type="info">{{ page.props.status }}</Alert>

        <slot />

        <div v-if="$slots.footer" class="text-sm text-muted"><slot name="footer" /></div>
    </main>
</template>
