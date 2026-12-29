<!-- El contenido de una pantalla de acceso: título, tarjeta con sus avisos y, debajo, los enlaces. -->
<script setup lang="ts">
import { Head, usePage } from '@inertiajs/vue3';
import { KoreAlert } from '@kore-ui/vue';
import { computed } from 'vue';

const { statusType = 'info' } = defineProps<{
    title: string;
    /** El encabezado, si no es el título de la pestaña. */
    heading?: string;
    description?: string;
    statusType?: 'info' | 'success';
    /** Sin tarjeta: el contenido va directamente sobre el fondo. */
    plain?: boolean;
}>();

const page = usePage();
const error = computed(() => Object.values(page.props.errors ?? {}).flat()[0]);
</script>

<template>
    <Head :title="`${title} · ${page.props.name}`" />

    <header class="text-center" :class="plain ? 'space-y-1' : 'space-y-2'">
        <h1 :class="plain ? 'text-xl font-semibold' : 'text-2xl font-bold tracking-tight'">{{ heading ?? title }}</h1>
        <p v-if="description" class="text-sm text-kore-muted-fg">{{ description }}</p>
    </header>

    <div :class="{ 'rounded-xl border border-kore-border bg-kore-surface p-6 shadow-sm': !plain }">
        <KoreAlert
            v-if="page.props.status"
            :type="statusType"
            live="polite"
            :description="page.props.status"
            class="mb-4"
        />
        <KoreAlert v-if="error" type="destructive" live="assertive" :description="String(error)" class="mb-4" />

        <slot />
    </div>

    <div v-if="$slots.footer" class="text-center text-sm text-kore-muted-fg"><slot name="footer" /></div>
</template>
