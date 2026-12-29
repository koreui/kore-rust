<!-- El marco de las pantallas de acceso. Persistente; el título y la tarjeta los pone `AuthCard`. -->
<script setup lang="ts">
import { usePage } from '@inertiajs/vue3';
import { KoreThemeSwitch, KoreToaster } from '@kore-ui/vue';
import { useKoreFlash } from '@kore-ui/vue/inertia';
import BrandLink from '@/components/BrandLink.vue';

const page = usePage();
const year = new Date().getFullYear();

useKoreFlash();
</script>

<template>
    <div aria-hidden="true" class="pointer-events-none fixed inset-0 -z-10 overflow-hidden">
        <div class="absolute inset-0 bg-gradient-to-b from-kore-primary/5 via-transparent to-transparent" />
        <div
            class="absolute top-0 left-1/2 h-[600px] w-[800px] -translate-x-1/2 rounded-full bg-kore-primary/10 opacity-30 blur-3xl"
        />
    </div>

    <div class="relative flex min-h-screen flex-col">
        <header class="flex items-center justify-between px-6 py-5 sm:px-8">
            <BrandLink href="/" :name="page.props.name" />
            <KoreThemeSwitch size="sm" />
        </header>

        <main class="flex flex-1 items-center justify-center px-4 py-8 sm:px-6">
            <div class="w-full max-w-sm space-y-6"><slot /></div>
        </main>

        <footer class="px-6 py-4 text-center text-xs text-kore-muted-fg">© {{ year }} {{ page.props.name }}</footer>
    </div>

    <KoreToaster />
</template>
