<script setup lang="ts">
import { Head, Link, usePage } from '@inertiajs/vue3';
import CopyButton from '@/components/CopyButton.vue';
import ThemeSwitch from '@/components/ThemeSwitch.vue';
import { buttonClass } from '@/lib/button';
import { useT } from '@/lib/t';

const start = `cp .env.example .env
docker compose up -d
npm install
cargo run -- key:generate
cargo run -- migrate --seed
npm run dev`;

/** `toggle` es la variable que lo enciende; sin ella, está siempre. */
const contents: { name: string; description: string; toggle?: string }[] = [
    {
        name: 'Cuentas',
        description: 'Registro, recuperación de contraseña, verificación de correo, 2FA y códigos por correo.',
    },
    {
        name: 'Permisos',
        description: 'Roles y permisos como enums: uno mal escrito no compila, y TypeScript recibe los mismos tipos.',
    },
    {
        name: 'Usuarios',
        description: 'El módulo de referencia: la página y la API comparten validación, casos de uso y listado.',
    },
    {
        name: 'API',
        description: 'Tokens por dispositivo, errores con un código estable y especificación OpenAPI.',
        toggle: 'API_ENABLED',
    },
    {
        name: 'Archivos',
        description: 'Discos locales o S3, direcciones firmadas y versiones archivadas.',
        toggle: 'FILES_ENABLED',
    },
    { name: 'PDF', description: 'Documentos a partir de HTML, con Gotenberg.', toggle: 'PDF_ENABLED' },
    {
        name: 'Webhooks',
        description: 'Entregas firmadas, con reintentos y registro de cada intento.',
        toggle: 'WEBHOOKS_ENABLED',
    },
    { name: 'Inquilinos', description: 'Un inquilino por dominio.', toggle: 'TENANCY_ENABLED' },
    {
        name: 'Copias de seguridad',
        description: 'Base de datos y archivos en un zip cifrado, con retención y avisos.',
        toggle: 'BACKUP_ENABLED',
    },
    { name: 'Salud', description: 'Base de datos, caché, disco, agenda y cola, para personas y para monitores.' },
];

defineProps<{ docs_url: string | null }>();

const page = usePage();
const t = useT();
</script>

<template>
    <div class="mx-auto max-w-4xl px-4">
        <Head :title="page.props.name" />

        <header class="flex items-center justify-between gap-4 py-4">
            <span class="font-semibold">{{ page.props.name }}</span>
            <ThemeSwitch />
        </header>

        <main class="grid grid-cols-1 gap-14 py-12 md:py-20">
            <section class="grid max-w-2xl gap-5">
                <h1 class="text-3xl font-semibold text-balance md:text-4xl">
                    {{ t('Una base para aplicaciones en Laravel Rust') }}
                </h1>
                <p class="text-lg text-muted">
                    {{
                        t(
                            'Monolito modular con Inertia, Vue y PostgreSQL. Trae hechas las cuentas, los permisos y la API; lo demás se enciende cuando hace falta.',
                        )
                    }}
                </p>
                <div class="flex flex-wrap items-center gap-3">
                    <Link v-if="page.props.auth" href="/dashboard" :class="buttonClass()">{{ t('Ir al panel') }}</Link>
                    <template v-else>
                        <Link href="/register" :class="buttonClass()">{{ t('Crear cuenta') }}</Link>
                        <Link href="/login" :class="buttonClass('secondary')">{{ t('Iniciar sesión') }}</Link>
                    </template>
                    <a v-if="docs_url" :href="docs_url" class="px-2 text-accent hover:underline">
                        {{ t('Documentación') }}
                    </a>
                </div>
            </section>

            <section class="grid grid-cols-1 gap-4">
                <div class="flex flex-wrap items-center justify-between gap-3">
                    <h2 class="text-xl font-semibold">{{ t('Arrancar en local') }}</h2>
                    <CopyButton :value="start" />
                </div>
                <pre
                    class="overflow-x-auto rounded-lg border border-line bg-surface p-4 text-sm leading-relaxed"
                ><code>{{ start }}</code></pre>
            </section>

            <section class="grid gap-4">
                <h2 class="text-xl font-semibold">{{ t('Qué incluye') }}</h2>
                <dl class="divide-y divide-line border-y border-line">
                    <div
                        v-for="{ name, description, toggle } in contents"
                        :key="name"
                        class="grid gap-x-6 gap-y-1 py-3 sm:grid-cols-[11rem_1fr]"
                    >
                        <dt class="font-medium">{{ t(name) }}</dt>
                        <dd class="text-muted">
                            {{ t(description) }}
                            <code v-if="toggle" class="mt-1 block text-xs">{{ toggle }}</code>
                        </dd>
                    </div>
                </dl>
            </section>
        </main>

        <footer class="flex flex-wrap gap-4 border-t border-line py-6 text-sm text-muted">
            <span>{{ page.props.name }}</span>
            <a href="/up" class="hover:underline">{{ t('Estado') }}</a>
        </footer>
    </div>
</template>
