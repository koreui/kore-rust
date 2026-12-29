<!-- El título de una pantalla con sesión, en la pestaña y en la página, con sus acciones al lado. -->
<script setup lang="ts">
import { Head, usePage } from '@inertiajs/vue3';

defineProps<{ title: string }>();

const page = usePage();
</script>

<template>
    <Head :title="`${title} · ${page.props.name}`" />

    <div class="mb-6 flex flex-wrap items-center justify-between gap-3">
        <h1 class="text-2xl font-bold tracking-tight">{{ title }}</h1>
        <div v-if="$slots.default" class="flex items-center gap-2"><slot /></div>
    </div>
</template>
