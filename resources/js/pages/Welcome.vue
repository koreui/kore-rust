<script setup lang="ts">
import { Head, Link, usePage } from '@inertiajs/vue3';
import { KoreAlert, KoreButton, KoreClipboard, KoreInput, KoreToggle } from '@kore-ui/vue';
import {
    ArrowRight,
    Braces,
    Building2,
    Check,
    Copy,
    DatabaseBackup,
    FileText,
    FolderOpen,
    Gauge,
    HeartPulse,
    KeyRound,
    Mail,
    ShieldCheck,
    Sparkles,
    User,
    Users,
    Webhook,
} from '@lucide/vue';
import { computed, ref, type Component } from 'vue';
import PublicLayout from '@/layouts/PublicLayout.vue';
import { useT } from '@/lib/t';

defineOptions({ layout: PublicLayout });

const { docs_url } = defineProps<{ docs_url: string | null }>();

const repository = 'https://github.com/koreui/kore-rust';
const clone = `git clone ${repository}`;
const start = `cp .env.example .env
docker compose up -d
npm install
cargo run -- key:generate
cargo run -- migrate --seed
npm run dev`;

const page = usePage();
const t = useT();
const year = new Date().getFullYear();

const stats = [
    { value: 'cargo test', label: t('Suite de tests') },
    { value: '1.99+', label: 'Rust' },
    { value: '0.7', label: 'Laravel Rust' },
    { value: 'MIT', label: t('Licencia') },
];

/** `toggle` es la variable que lo enciende; sin ella, está siempre. */
const features: { icon: Component; name: string; description: string; toggle?: string }[] = [
    {
        icon: ShieldCheck,
        name: t('Cuentas'),
        description: t('Registro, recuperación de contraseña, verificación de correo, 2FA y códigos por correo.'),
    },
    {
        icon: KeyRound,
        name: t('Permisos'),
        description: t(
            'Roles y permisos como enums: uno mal escrito no compila, y TypeScript recibe los mismos tipos.',
        ),
    },
    {
        icon: Users,
        name: t('Usuarios'),
        description: t('El módulo de referencia: la página y la API comparten validación, casos de uso y listado.'),
    },
    {
        icon: Sparkles,
        name: t('AI-friendly'),
        description: t('Servidor MCP, CLAUDE.md, AGENTS.md y skills propios para que la IA cree módulos sola.'),
    },
    {
        icon: Gauge,
        name: t('Calidad incluida'),
        description: t('Clippy sin avisos, reglas de arquitectura, tests en Rust y Playwright. Hooks de Git y CI.'),
    },
    {
        icon: Braces,
        name: t('API'),
        description: t('Tokens por dispositivo, errores con un código estable y especificación OpenAPI.'),
        toggle: 'API_ENABLED',
    },
    {
        icon: FolderOpen,
        name: t('Archivos'),
        description: t('Discos locales o S3, direcciones firmadas y versiones archivadas.'),
        toggle: 'FILES_ENABLED',
    },
    {
        icon: FileText,
        name: t('PDF'),
        description: t('Documentos a partir de HTML, con Gotenberg.'),
        toggle: 'PDF_ENABLED',
    },
    {
        icon: Webhook,
        name: t('Webhooks'),
        description: t('Entregas firmadas, con reintentos y registro de cada intento.'),
        toggle: 'WEBHOOKS_ENABLED',
    },
    {
        icon: Building2,
        name: t('Inquilinos'),
        description: t('Un inquilino por dominio.'),
        toggle: 'TENANCY_ENABLED',
    },
    {
        icon: DatabaseBackup,
        name: t('Copias de seguridad'),
        description: t('Base de datos y archivos en un zip cifrado, con retención y avisos.'),
        toggle: 'BACKUP_ENABLED',
    },
    {
        icon: HeartPulse,
        name: t('Salud'),
        description: t('Base de datos, caché, disco, agenda y cola, para personas y para monitores.'),
    },
];

const docsLink = computed(() => (docs_url?.startsWith('/') ? Link : 'a'));
const sample = ref({ name: '', email: '', notifications: false });
</script>

<template>
    <Head :title="page.props.name" />

    <section class="relative isolate overflow-hidden">
        <div aria-hidden="true" class="absolute inset-0 -z-10">
            <div class="absolute inset-0 bg-gradient-to-b from-kore-primary/5 via-transparent to-transparent" />
            <div
                class="absolute top-0 left-1/2 h-[600px] w-[800px] -translate-x-1/2 rounded-full bg-kore-primary/10 opacity-30 blur-3xl"
            />
        </div>

        <div class="mx-auto max-w-7xl px-4 pt-20 pb-16 text-center sm:px-6 sm:pt-28 sm:pb-20 lg:px-8">
            <div
                class="mb-6 inline-flex items-center gap-2 rounded-full border border-kore-border bg-kore-surface px-4 py-1.5 text-sm"
            >
                <span aria-hidden="true" class="flex h-2 w-2 animate-pulse rounded-full bg-kore-success" />
                <span class="text-kore-muted-fg">{{ t('v0.1 disponible') }}</span>
                <component :is="docsLink" v-if="docs_url" :href="docs_url" class="font-medium text-kore-primary-text">
                    {{ t('Ver docs') }} <span aria-hidden="true">&rarr;</span>
                </component>
            </div>

            <h1 class="mx-auto max-w-4xl text-4xl font-extrabold tracking-tight sm:text-5xl lg:text-6xl">
                {{ t('Boilerplate Laravel Rust') }}
                <span class="block bg-gradient-to-r from-kore-primary to-kore-info bg-clip-text pb-1 text-transparent">
                    {{ t('listo para construir') }}
                </span>
            </h1>

            <p class="mx-auto mt-6 max-w-2xl text-lg text-kore-muted-fg sm:text-xl">
                {{
                    t(
                        'Monolito modular con Inertia, Vue y PostgreSQL. Trae hechas las cuentas, los permisos y la API; lo demás se enciende cuando hace falta.',
                    )
                }}
            </p>

            <div class="mt-8 flex flex-col items-center justify-center gap-4 sm:flex-row">
                <Link
                    :href="page.props.auth ? '/dashboard' : '/register'"
                    class="inline-flex items-center gap-2 rounded-xl bg-kore-primary px-6 py-3 text-base font-semibold text-kore-primary-fg shadow-lg shadow-kore-primary/25 transition-opacity hover:opacity-90"
                >
                    {{ page.props.auth ? t('Ir al panel') : t('Empezar ahora') }}
                    <ArrowRight aria-hidden="true" class="h-4 w-4" />
                </Link>
                <Link
                    v-if="!page.props.auth"
                    href="/login"
                    class="inline-flex items-center gap-2 rounded-xl border border-kore-border bg-kore-surface px-6 py-3 text-base font-semibold transition-colors hover:bg-kore-muted"
                >
                    {{ t('Iniciar sesión') }}
                </Link>
            </div>

            <div class="mx-auto mt-10 max-w-lg">
                <div
                    class="flex items-center gap-2 rounded-xl border border-kore-border bg-kore-surface px-4 py-3 font-mono text-sm"
                >
                    <span aria-hidden="true" class="text-kore-muted-fg">$</span>
                    <code class="min-w-0 flex-1 text-left break-words">{{ clone }}</code>
                    <KoreClipboard v-slot="{ copy, copied }" :text="clone">
                        <button
                            type="button"
                            class="cursor-pointer text-kore-muted-fg transition-colors hover:text-kore-fg"
                            :aria-label="copied ? t('Comando copiado') : t('Copiar el comando')"
                            @click="copy"
                        >
                            <Check v-if="copied" aria-hidden="true" class="h-4 w-4 text-kore-success" />
                            <Copy v-else aria-hidden="true" class="h-4 w-4" />
                        </button>
                    </KoreClipboard>
                </div>
            </div>
        </div>
    </section>

    <section :aria-label="t('En cifras')" class="border-y border-kore-border bg-kore-surface/50">
        <div class="mx-auto max-w-7xl px-4 py-10 sm:px-6 lg:px-8">
            <dl class="grid grid-cols-2 gap-6 sm:grid-cols-4">
                <div v-for="{ value, label } in stats" :key="label" class="flex flex-col-reverse text-center">
                    <dt class="mt-1 text-sm text-kore-muted-fg">{{ label }}</dt>
                    <dd class="text-3xl font-bold text-kore-primary-text">{{ value }}</dd>
                </div>
            </dl>
        </div>
    </section>

    <section id="features" class="py-20">
        <div class="mx-auto max-w-7xl px-4 sm:px-6 lg:px-8">
            <div class="mb-12 text-center">
                <h2 class="text-3xl font-bold tracking-tight">{{ t('Todo lo que necesitas') }}</h2>
                <p class="mt-3 text-lg text-kore-muted-fg">
                    {{ t('Para que dejes de armar el mismo setup en cada proyecto.') }}
                </p>
            </div>

            <div class="grid gap-6 sm:grid-cols-2 lg:grid-cols-3">
                <div
                    v-for="{ icon, name, description, toggle } in features"
                    :key="name"
                    class="rounded-xl border border-kore-border bg-kore-surface p-6 transition-colors hover:border-kore-primary/50"
                >
                    <div
                        aria-hidden="true"
                        class="mb-4 flex h-10 w-10 items-center justify-center rounded-lg bg-kore-primary/10"
                    >
                        <component :is="icon" class="h-5 w-5 text-kore-primary-text" />
                    </div>
                    <h3 class="mb-2 font-semibold">{{ name }}</h3>
                    <p class="text-sm text-kore-muted-fg">{{ description }}</p>
                    <code v-if="toggle" class="mt-2 block font-mono text-xs text-kore-muted-fg">{{ toggle }}</code>
                </div>
            </div>
        </div>
    </section>

    <section class="border-t border-kore-border bg-kore-surface/30 py-20">
        <div class="mx-auto max-w-7xl px-4 sm:px-6 lg:px-8">
            <div class="mb-12 text-center">
                <h2 class="text-3xl font-bold tracking-tight">{{ t('koreUi por dentro') }}</h2>
                <p class="mt-3 text-lg text-kore-muted-fg">{{ t('Componentes reales, no screenshots.') }}</p>
            </div>

            <div class="grid gap-8 lg:grid-cols-2">
                <div class="rounded-xl border border-kore-border bg-kore-bg p-6 sm:p-8">
                    <h3 class="mb-4 text-sm font-semibold tracking-wider text-kore-muted-fg uppercase">
                        {{ t('Formularios') }}
                    </h3>
                    <div class="space-y-4">
                        <KoreInput
                            v-model="sample.name"
                            :label="t('Nombre completo')"
                            placeholder="Ada Lovelace"
                            :icon="User"
                            autocomplete="off"
                        />
                        <KoreInput
                            v-model="sample.email"
                            :label="t('Email')"
                            type="email"
                            placeholder="ada@example.com"
                            :icon="Mail"
                            autocomplete="off"
                        />
                        <KoreToggle v-model="sample.notifications" :label="t('Notificaciones por correo')" />
                        <div class="flex gap-3 pt-2">
                            <KoreButton :label="t('Guardar')" :icon="Check" />
                            <KoreButton :label="t('Cancelar')" variant="outline" />
                        </div>
                    </div>
                </div>

                <div class="space-y-6">
                    <div class="rounded-xl border border-kore-border bg-kore-bg p-6">
                        <h3 class="mb-4 text-sm font-semibold tracking-wider text-kore-muted-fg uppercase">
                            {{ t('Botones') }}
                        </h3>
                        <div class="flex flex-wrap gap-3">
                            <KoreButton label="Primary" />
                            <KoreButton label="Outline" variant="outline" />
                            <KoreButton label="Ghost" variant="ghost" />
                            <KoreButton label="Soft" variant="soft" />
                            <KoreButton label="Destructive" color="destructive" />
                        </div>
                    </div>

                    <div class="rounded-xl border border-kore-border bg-kore-bg p-6">
                        <h3 class="mb-4 text-sm font-semibold tracking-wider text-kore-muted-fg uppercase">
                            {{ t('Alertas') }}
                        </h3>
                        <div class="space-y-3">
                            <KoreAlert
                                type="info"
                                title-as="h4"
                                :title="t('Información')"
                                :description="t('Tu sesión expira en 15 minutos.')"
                            />
                            <KoreAlert
                                type="success"
                                title-as="h4"
                                :title="t('Listo')"
                                :description="t('El módulo Users se generó correctamente.')"
                            />
                        </div>
                    </div>
                </div>
            </div>
        </div>
    </section>

    <section class="border-t border-kore-border">
        <div class="mx-auto max-w-4xl px-4 py-20 text-center sm:px-6 lg:px-8">
            <h2 class="text-3xl font-bold tracking-tight">{{ t('¿Listo para empezar?') }}</h2>
            <p class="mx-auto mt-3 max-w-lg text-lg text-kore-muted-fg">
                {{ t('Clona, ejecuta estos comandos y ya tienes cuentas, permisos, API y un módulo Users completo.') }}
            </p>

            <div class="mx-auto mt-8 max-w-md rounded-xl border border-kore-border bg-kore-surface text-left">
                <div class="flex items-center justify-between gap-3 border-b border-kore-border px-4 py-2">
                    <h3 class="text-sm font-semibold">{{ t('Arrancar en local') }}</h3>
                    <KoreClipboard v-slot="{ copy, copied }" :text="start">
                        <KoreButton
                            size="sm"
                            variant="ghost"
                            :icon="copied ? Check : Copy"
                            :label="copied ? t('Copiado') : t('Copiar')"
                            @click="copy"
                        />
                    </KoreClipboard>
                </div>
                <pre
                    tabindex="0"
                    :aria-label="t('Arrancar en local')"
                    class="overflow-x-auto px-4 py-3 font-mono text-sm leading-relaxed"
                ><code>{{ start }}</code></pre>
            </div>

            <div class="mt-8 flex justify-center gap-4">
                <Link
                    :href="page.props.auth ? '/dashboard' : '/register'"
                    class="inline-flex items-center gap-2 rounded-xl bg-kore-primary px-6 py-3 text-base font-semibold text-kore-primary-fg shadow-lg shadow-kore-primary/25 transition-opacity hover:opacity-90"
                >
                    {{ page.props.auth ? t('Ir al panel') : t('Crear mi cuenta') }}
                    <ArrowRight aria-hidden="true" class="h-4 w-4" />
                </Link>
            </div>
        </div>
    </section>

    <footer class="border-t border-kore-border bg-kore-surface">
        <div class="mx-auto max-w-7xl px-4 py-12 sm:px-6 lg:px-8">
            <div class="flex flex-col items-center gap-4 sm:flex-row sm:justify-between">
                <div class="flex items-center gap-2">
                    <div
                        aria-hidden="true"
                        class="flex h-6 w-6 items-center justify-center rounded bg-kore-primary text-xs font-bold text-kore-primary-fg"
                    >
                        {{ page.props.name.charAt(0).toUpperCase() }}
                    </div>
                    <span class="text-sm text-kore-muted-fg"
                        >{{ page.props.name }} &copy; {{ year }}. MIT License.</span
                    >
                </div>
                <div class="flex items-center gap-4 text-sm">
                    <component
                        :is="docsLink"
                        v-if="docs_url"
                        :href="docs_url"
                        class="text-kore-muted-fg transition-colors hover:text-kore-fg"
                    >
                        {{ t('Docs') }}
                    </component>
                    <a
                        href="/up"
                        class="inline-flex items-center gap-1.5 text-kore-muted-fg transition-colors hover:text-kore-fg"
                    >
                        <span aria-hidden="true" class="h-1.5 w-1.5 rounded-full bg-kore-success" />
                        {{ t('Estado') }}
                    </a>
                    <a :href="repository" class="text-kore-muted-fg transition-colors hover:text-kore-fg">GitHub</a>
                </div>
            </div>
        </div>
    </footer>
</template>
