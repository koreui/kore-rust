<!-- El marco de las páginas que se leen sin sesión: documentación y referencia de la API. Se usa como layout. -->
<script setup lang="ts">
import { Link, usePage } from '@inertiajs/vue3';
import { KoreThemeSwitch } from '@kore-ui/vue';
import BrandLink from '@/components/BrandLink.vue';
import { useT } from '@/lib/t';

const page = usePage();
const t = useT();
</script>

<template>
    <header class="sticky top-0 z-50 border-b border-kore-border/50 bg-kore-bg/80 backdrop-blur-lg">
        <div class="mx-auto flex h-16 max-w-7xl items-center justify-between px-4 sm:px-6 lg:px-8">
            <BrandLink href="/" :name="page.props.name" />

            <nav :aria-label="t('Sitio')" class="hidden items-center gap-6 text-sm md:flex">
                <Link
                    v-if="page.props.toggles.docs"
                    href="/docs"
                    class="text-kore-muted-fg transition-colors hover:text-kore-fg"
                >
                    {{ t('Documentación') }}
                </Link>
                <a href="/#features" class="text-kore-muted-fg transition-colors hover:text-kore-fg">
                    {{ t('Características') }}
                </a>
                <a
                    href="https://github.com/koreui/kore-rust"
                    class="text-kore-muted-fg transition-colors hover:text-kore-fg"
                >
                    GitHub
                </a>
            </nav>

            <div class="flex items-center gap-3">
                <KoreThemeSwitch size="sm" />
                <Link
                    v-if="!page.props.auth"
                    href="/login"
                    class="hidden text-sm text-kore-muted-fg transition-colors hover:text-kore-fg sm:inline"
                >
                    {{ t('Iniciar sesión') }}
                </Link>
                <Link
                    :href="page.props.auth ? '/dashboard' : '/register'"
                    class="inline-flex items-center rounded-lg bg-kore-primary px-4 py-2 text-sm font-medium text-kore-primary-fg transition-opacity hover:opacity-90"
                >
                    {{ page.props.auth ? t('Ir al panel') : t('Empezar') }}
                </Link>
            </div>
        </div>
    </header>

    <main><slot /></main>
</template>
