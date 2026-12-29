<script setup lang="ts">
import { Link, usePage } from '@inertiajs/vue3';
import { ArrowUpRight, BookOpen, KeyRound, Layers, ShieldCheck, Users } from '@lucide/vue';
import { computed } from 'vue';
import PageHeader from '@/components/PageHeader.vue';
import AppLayout from '@/layouts/AppLayout.vue';
import { useT } from '@/lib/t';
import { useCan } from '@/lib/use-can';

defineOptions({ layout: AppLayout });

const icons = { users: Users, permissions: ShieldCheck, modules: Layers };

interface Stat {
    icon: keyof typeof icons;
    label: string;
    value: number;
}

defineProps<{ stats: Stat[] }>();

const page = usePage();
const t = useT();
const can = useCan();

const shortcuts = computed(() =>
    [
        {
            visible: can('users.view'),
            href: '/users',
            icon: Users,
            title: t('Gestionar usuarios'),
            description: t('Crear, editar y asignar roles a los usuarios del sistema.'),
        },
        {
            visible: page.props.toggles.passkeys,
            href: '/user/passkeys',
            icon: KeyRound,
            title: t('Passkeys'),
            description: t('Entra con la huella, la cara o el PIN del dispositivo, sin contraseña.'),
        },
        {
            visible: page.props.toggles.docs,
            href: '/docs',
            icon: BookOpen,
            title: t('Documentación'),
            description: t('Arquitectura, patrón CRUD, autorización y deployment.'),
        },
    ].filter(({ visible }) => visible),
);
</script>

<template>
    <PageHeader :title="t('Dashboard')" />

    <div class="rounded-2xl border border-kore-border bg-kore-surface p-8">
        <h2 class="text-2xl font-bold tracking-tight">
            {{ t('Hola, :name', { name: page.props.auth?.name ?? '' }) }} <span aria-hidden="true">👋</span>
        </h2>
        <p class="mt-1.5 text-kore-muted-fg">
            {{
                t('Bienvenido a tu boilerplate :app. Empieza por gestionar usuarios o consulta la documentación.', {
                    app: page.props.name,
                })
            }}
        </p>
    </div>

    <dl class="mt-6 grid grid-cols-1 gap-4 md:grid-cols-3">
        <div
            v-for="{ icon, label, value } in stats"
            :key="icon"
            class="rounded-xl border border-kore-border bg-kore-surface p-5"
        >
            <dt class="flex items-center justify-between">
                <span class="text-xs font-semibold tracking-wider text-kore-muted-fg uppercase">{{ label }}</span>
                <span aria-hidden="true" class="flex h-8 w-8 items-center justify-center rounded-lg bg-kore-primary/10">
                    <component :is="icons[icon]" class="h-4 w-4 text-kore-primary-text" />
                </span>
            </dt>
            <dd class="mt-3 font-mono text-3xl font-bold tracking-tight">{{ value }}</dd>
        </div>
    </dl>

    <div class="mt-8 grid grid-cols-1 gap-4 md:grid-cols-2">
        <Link
            v-for="{ href, icon, title, description } in shortcuts"
            :key="href"
            :href="href"
            class="group flex items-start justify-between gap-4 rounded-xl border border-kore-border bg-kore-surface p-5 transition-colors hover:border-kore-primary/50"
        >
            <div>
                <div
                    aria-hidden="true"
                    class="flex h-10 w-10 items-center justify-center rounded-lg bg-kore-primary/10"
                >
                    <component :is="icon" class="h-5 w-5 text-kore-primary-text" />
                </div>
                <h3 class="mt-3 font-semibold">{{ title }}</h3>
                <p class="mt-1 text-sm text-kore-muted-fg">{{ description }}</p>
            </div>
            <ArrowUpRight
                aria-hidden="true"
                class="h-4 w-4 shrink-0 text-kore-muted-fg transition-transform group-hover:translate-x-0.5 group-hover:-translate-y-0.5"
            />
        </Link>
    </div>
</template>
