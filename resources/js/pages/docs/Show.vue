<script setup lang="ts">
import { Head, Link, router } from '@inertiajs/vue3';
import { useT } from '@/lib/t';

interface Props {
    document: { path: string; title: string; html: string; headings: { id: string; text: string }[] };
    source_url: string | null;
    /** Sólo en el índice. */
    entries: { path: string; title: string }[] | null;
}

defineProps<Props>();

const t = useT();

/** Los enlaces del HTML son `<a>` normales: los que van a otro documento se visitan sin recargar. */
function visitInternalLink(event: MouseEvent) {
    const link = event.target instanceof Element ? event.target.closest('a') : null;
    const href = link?.getAttribute('href');

    if (!href?.startsWith('/docs') || event.metaKey || event.ctrlKey || event.shiftKey || event.altKey) {
        return;
    }

    event.preventDefault();
    router.visit(href);
}
</script>

<template>
    <div class="mx-auto grid max-w-6xl grid-cols-1 gap-8 px-4 py-8 lg:grid-cols-[minmax(0,1fr)_16rem]">
        <Head :title="document.title" />

        <main class="grid min-w-0 grid-cols-1 content-start gap-6">
            <header class="grid gap-3">
                <nav :aria-label="t('Documentación')" class="flex flex-wrap gap-4 text-sm">
                    <Link v-if="!entries" href="/docs" class="text-accent hover:underline">
                        {{ t('Volver al índice') }}
                    </Link>
                    <a v-if="source_url" :href="source_url" class="text-accent hover:underline">
                        {{ t('Ver en GitHub') }}
                    </a>
                </nav>
                <h1 class="text-2xl font-semibold">{{ document.title }}</h1>
            </header>

            <!-- El servidor ya descartó el HTML crudo y los esquemas peligrosos (modules/docs/markdown.rs). -->
            <article class="docs-prose" @click="visitInternalLink" v-html="document.html" />

            <section v-if="entries" class="grid gap-3">
                <h2 class="text-lg font-semibold">{{ t('Todos los documentos') }}</h2>
                <ul class="grid gap-2">
                    <li v-for="{ path, title } in entries" :key="path">
                        <Link :href="`/docs/${path}`" class="text-accent hover:underline">{{ title }}</Link>
                        {{ ' ' }}
                        <span class="text-sm text-muted">{{ path }}</span>
                    </li>
                </ul>
            </section>
        </main>

        <nav
            v-if="document.headings.length > 0"
            :aria-label="t('En esta página')"
            class="order-first text-sm lg:order-none"
        >
            <div class="grid gap-2 lg:sticky lg:top-8">
                <p class="font-medium">{{ t('En esta página') }}</p>
                <ul class="grid gap-1">
                    <li v-for="{ id, text } in document.headings" :key="id">
                        <a :href="`#${id}`" class="text-muted hover:text-ink">{{ text }}</a>
                    </li>
                </ul>
            </div>
        </nav>
    </div>
</template>
