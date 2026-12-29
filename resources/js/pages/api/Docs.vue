<script setup lang="ts">
import { Head, usePage } from '@inertiajs/vue3';
import { KoreAlert, KoreButton } from '@kore-ui/vue';
import { Braces, Download } from '@lucide/vue';
import { computed, onMounted, ref, shallowRef } from 'vue';
import OpenapiOperation from '@/components/OpenapiOperation.vue';
import PublicLayout from '@/layouts/PublicLayout.vue';
import { byTag, type Document } from '@/lib/openapi';
import { useT } from '@/lib/t';

defineOptions({ layout: PublicLayout });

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
    <Head :title="`API · ${page.props.name}`" />

    <div class="mx-auto max-w-4xl px-4 py-12 sm:px-6 lg:px-8">
        <header class="border-b border-kore-border pb-8">
            <div class="flex flex-wrap items-center gap-3">
                <Braces aria-hidden="true" class="size-7 text-kore-primary-text" />
                <h1 class="text-3xl font-bold tracking-tight sm:text-4xl">{{ spec?.info.title ?? 'API' }}</h1>
            </div>

            <p class="mt-4 max-w-2xl text-kore-muted-fg">
                {{ t('Las peticiones llevan el token en la cabecera Authorization: Bearer.') }}
            </p>

            <div class="mt-6">
                <KoreButton
                    :href="SOURCE"
                    :label="t('Descargar OpenAPI')"
                    :icon="Download"
                    variant="outline"
                    size="sm"
                />
            </div>
        </header>

        <div class="mt-10 space-y-10">
            <KoreAlert
                v-if="failed"
                type="destructive"
                live="assertive"
                :description="t('No se pudo cargar la especificación.')"
            />
            <p v-else-if="!spec" class="text-kore-muted-fg">{{ t('Cargando…') }}</p>

            <template v-if="spec">
                <section v-for="[tag, operations] in groups" :key="tag" class="space-y-3">
                    <h2 class="text-xl font-semibold">{{ tag }}</h2>
                    <OpenapiOperation
                        v-for="operation in operations"
                        :key="`${operation.method} ${operation.path}`"
                        :spec="spec"
                        :operation="operation"
                    />
                </section>
            </template>
        </div>
    </div>
</template>
