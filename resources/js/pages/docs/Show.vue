<script setup lang="ts">
import { Head, Link, router, usePage } from '@inertiajs/vue3';
import { KoreBreadcrumbs, KoreButton } from '@kore-ui/vue';
import { ArrowLeft, BookOpen, CodeXml } from '@lucide/vue';
import { computed } from 'vue';
import PublicLayout from '@/layouts/PublicLayout.vue';
import { useT } from '@/lib/t';

defineOptions({ layout: PublicLayout });

interface Props {
    document: { path: string; title: string; html: string; headings: { id: string; text: string }[] };
    source_url: string | null;
    /** Sólo en el índice. */
    entries: { path: string; title: string }[] | null;
}

const { document } = defineProps<Props>();

const page = usePage();
const t = useT();
// Sólo la primera navega: `docs/modules` es una carpeta, no una página...
const breadcrumbs = computed(() => [
    { label: t('Docs'), href: '/docs' },
    ...document.path.split('/').map((label) => ({ label })),
]);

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
    <Head :title="`${document.title} · ${page.props.name}`" />

    <!-- El servidor ya descartó el HTML crudo y los esquemas peligrosos (modules/docs/markdown.rs). -->
    <div v-if="entries" class="mx-auto max-w-4xl px-4 py-12 sm:px-6 lg:px-8">
        <header class="border-b border-kore-border pb-8">
            <div class="flex flex-wrap items-center gap-3">
                <BookOpen aria-hidden="true" class="size-7 text-kore-primary-text" />
                <h1 class="text-3xl font-bold tracking-tight sm:text-4xl">{{ document.title }}</h1>
            </div>

            <p class="mt-4 max-w-2xl text-kore-muted-fg">
                {{
                    t(
                        'Los Markdown de docs/ servidos por la propia aplicación. Se enciende con DOCS_ENABLED y se apaga en producción.',
                    )
                }}
            </p>

            <div v-if="source_url" class="mt-6">
                <KoreButton
                    :href="source_url"
                    target="_blank"
                    :label="t('Ver en GitHub')"
                    :icon="CodeXml"
                    variant="outline"
                    size="sm"
                />
            </div>
        </header>

        <article class="docs-prose mt-10" @click="visitInternalLink" v-html="document.html" />

        <section class="mt-10 border-t border-kore-border pt-6">
            <h2 class="text-xl font-semibold">{{ t('Todos los documentos') }}</h2>
            <ul class="mt-4 space-y-2">
                <li v-for="{ path, title } in entries" :key="path">
                    <Link :href="`/docs/${path}`" class="text-kore-primary-text underline underline-offset-2">{{
                        title
                    }}</Link>
                    {{ ' ' }}
                    <span class="text-sm text-kore-muted-fg">{{ path }}</span>
                </li>
            </ul>
        </section>
    </div>

    <div v-else class="mx-auto max-w-7xl px-4 py-10 sm:px-6 lg:px-8">
        <KoreBreadcrumbs :items="breadcrumbs" size="sm" class="mb-6" />

        <div class="lg:flex lg:gap-12">
            <article class="min-w-0 flex-1">
                <header class="border-b border-kore-border pb-6">
                    <h1 class="text-3xl font-bold tracking-tight">{{ document.title }}</h1>

                    <div class="mt-4 flex flex-wrap items-center gap-2">
                        <KoreButton
                            :as="Link"
                            href="/docs"
                            :label="t('Índice')"
                            :icon="ArrowLeft"
                            variant="ghost"
                            size="sm"
                        />
                        <KoreButton
                            v-if="source_url"
                            :href="source_url"
                            target="_blank"
                            :label="t('Ver en GitHub')"
                            :icon="CodeXml"
                            variant="outline"
                            size="sm"
                        />
                    </div>
                </header>

                <div class="docs-prose mt-8" @click="visitInternalLink" v-html="document.html" />
            </article>

            <nav
                v-if="document.headings.length > 2"
                aria-labelledby="docs-en-esta-pagina"
                class="mt-12 shrink-0 border-t border-kore-border pt-6 lg:sticky lg:top-24 lg:mt-0 lg:w-60 lg:self-start lg:border-t-0 lg:border-l lg:pt-0 lg:pl-6"
            >
                <h2 id="docs-en-esta-pagina" class="text-xs font-semibold tracking-wide text-kore-muted-fg uppercase">
                    {{ t('En esta página') }}
                </h2>

                <ul class="mt-3 space-y-2 text-sm">
                    <li v-for="{ id, text } in document.headings" :key="id">
                        <a :href="`#${id}`" class="block text-kore-muted-fg transition-colors hover:text-kore-fg">
                            {{ text }}
                        </a>
                    </li>
                </ul>
            </nav>
        </div>
    </div>
</template>
