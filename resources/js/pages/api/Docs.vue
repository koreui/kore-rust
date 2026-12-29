<script setup lang="ts">
import { Head, usePage } from '@inertiajs/vue3';
import { computed, onMounted, ref, shallowRef } from 'vue';
import Alert from '@/components/Alert.vue';
import OpenapiOperation from '@/components/OpenapiOperation.vue';
import { buttonClass } from '@/lib/button';
import { byTag, type Document } from '@/lib/openapi';
import { useT } from '@/lib/t';

const SOURCE = '/api/docs.json';

const page = usePage();
const t = useT();
const spec = shallowRef<Document>();
const failed = ref(false);
const groups = computed(() => (spec.value ? byTag(spec.value) : []));

onMounted(async () => {
    try {
        const response = await fetch(SOURCE);

        if (!response.ok) {
            throw new Error(response.statusText);
        }

        spec.value = await response.json();
    } catch {
        failed.value = true;
    }
});
</script>

<template>
    <main class="mx-auto grid max-w-4xl grid-cols-1 gap-8 px-4 py-8">
        <Head :title="`API · ${page.props.name}`" />

        <header class="flex flex-wrap items-start justify-between gap-3">
            <div class="grid gap-1">
                <h1 class="text-2xl font-semibold">{{ spec?.info.title ?? 'API' }}</h1>
                <p class="text-sm text-muted">
                    {{ t('Las peticiones llevan el token en la cabecera Authorization: Bearer.') }}
                </p>
            </div>
            <a :href="SOURCE" :class="buttonClass('secondary')">{{ t('Descargar OpenAPI') }}</a>
        </header>

        <Alert v-if="failed" type="danger">{{ t('No se pudo cargar la especificación.') }}</Alert>
        <p v-else-if="!spec" class="text-muted">{{ t('Cargando…') }}</p>

        <template v-if="spec">
            <section v-for="[tag, operations] in groups" :key="tag" class="grid grid-cols-1 gap-3">
                <h2 class="text-lg font-semibold">{{ tag }}</h2>
                <OpenapiOperation
                    v-for="operation in operations"
                    :key="`${operation.method} ${operation.path}`"
                    :spec="spec"
                    :operation="operation"
                />
            </section>
        </template>
    </main>
</template>
