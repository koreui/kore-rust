<script setup lang="ts">
import { Head, Link } from '@inertiajs/vue3';
import { KoreButton, KoreResult } from '@kore-ui/vue';
import { computed } from 'vue';
import { useT } from '@/lib/t';

/** El texto del framework cuando la denegación no trae motivo. */
const plainDenial = 'This action is unauthorized.';

const { error } = defineProps<{ error: { status: number; message: string } }>();

const t = useT();
const message = computed(() => {
    if (error.status === 403 && error.message !== plainDenial) {
        return error.message;
    }

    const messages: Record<number, string> = {
        403: t('No tienes permiso para ver esta página.'),
        404: t('Esta página no existe.'),
        419: t('La página caducó. Recárgala y vuelve a intentarlo.'),
        429: t('Demasiadas peticiones. Espera un momento y vuelve a intentarlo.'),
        503: t('Estamos en mantenimiento. Vuelve en unos minutos.'),
    };

    return messages[error.status] ?? t('Algo falló de nuestro lado. Ya quedó registrado.');
});
const status = computed(() => {
    if (error.status === 403 || error.status === 404) {
        return error.status;
    }

    return error.status >= 500 && error.status !== 503 ? 500 : 'warning';
});
</script>

<template>
    <Head :title="message" />

    <main class="flex min-h-screen items-center justify-center px-4">
        <KoreResult
            title-as="h1"
            :status="status"
            :title="message"
            :description="t('Error :status', { status: error.status })"
        >
            <template #action>
                <KoreButton :as="Link" href="/" variant="outline" :label="t('Volver al inicio')" />
            </template>
        </KoreResult>
    </main>
</template>
