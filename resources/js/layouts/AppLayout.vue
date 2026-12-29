<script setup lang="ts">
import { Head, Link, usePage } from '@inertiajs/vue3';
import { LogOut, Menu, PanelLeft } from '@lucide/vue';
import { computed, ref } from 'vue';
import Avatar from '@/components/Avatar.vue';
import NotificationBell from '@/components/NotificationBell.vue';
import Spotlight from '@/components/Spotlight.vue';
import ThemeSwitch from '@/components/ThemeSwitch.vue';
import Toast from '@/components/Toast.vue';
import { navigation } from '@/lib/navigation';
import { useT } from '@/lib/t';
import { useCan } from '@/lib/use-can';

defineProps<{ title: string }>();

const iconButton =
    'inline-flex size-10 shrink-0 cursor-pointer items-center justify-center rounded-md text-muted hover:bg-line hover:text-ink';

const page = usePage();
const t = useT();
const can = useCan();
const open = ref(false);
const collapsed = ref(typeof localStorage !== 'undefined' && localStorage.getItem('sidebar') === 'collapsed');

const items = computed(() =>
    navigation.filter(
        ({ permission, toggle, superadmin }) =>
            (!permission || can(permission)) &&
            (!toggle || page.props.toggles[toggle]) &&
            (!superadmin || page.props.auth?.superadmin),
    ),
);
const groups = computed(() =>
    [...new Set(items.value.map(({ group }) => group))].map((name) => ({
        name,
        items: items.value.filter(({ group }) => group === name),
    })),
);

function isCurrent(href: string) {
    return page.url === href || page.url.startsWith(`${href}/`) || page.url.startsWith(`${href}?`);
}

function toggleSidebar() {
    collapsed.value = !collapsed.value;
    localStorage.setItem('sidebar', collapsed.value ? 'collapsed' : 'expanded');
}
</script>

<template>
    <div class="lg:flex">
        <Head :title="`${title} · ${page.props.name}`" />

        <a
            href="#contenido"
            class="sr-only focus:not-sr-only focus:fixed focus:top-2 focus:left-2 focus:z-50 focus:rounded-md focus:bg-surface focus:px-4 focus:py-2"
        >
            {{ t('Saltar al contenido') }}
        </a>

        <button
            v-if="open"
            type="button"
            :aria-label="t('Cerrar menú')"
            class="fixed inset-0 z-30 bg-black/50 lg:hidden"
            @click="open = false"
        />

        <aside
            class="fixed inset-y-0 left-0 z-40 flex w-64 flex-col gap-4 border-r border-line bg-surface p-3 lg:sticky lg:top-0 lg:visible lg:h-screen lg:translate-x-0"
            :class="{ 'invisible -translate-x-full': !open, 'lg:w-17': collapsed }"
        >
            <Link href="/dashboard" class="flex min-h-10 items-center gap-3 px-1.5 font-semibold">
                <span
                    class="inline-flex size-8 shrink-0 items-center justify-center rounded-md bg-accent text-sm text-on-accent"
                >
                    {{ page.props.name.charAt(0).toUpperCase() }}
                </span>
                <span class="truncate" :class="{ 'lg:sr-only': collapsed }">{{ page.props.name }}</span>
            </Link>

            <nav :aria-label="t('Principal')" class="grid flex-1 content-start gap-4 overflow-y-auto">
                <div v-for="group in groups" :key="group.name" class="grid gap-0.5">
                    <p class="px-3 pb-1 text-xs text-muted" :class="{ 'lg:sr-only': collapsed }">
                        {{ t(group.name) }}
                    </p>
                    <Link
                        v-for="{ href, label, icon } in group.items"
                        :key="href"
                        :href="href"
                        :title="collapsed ? t(label) : undefined"
                        :aria-current="isCurrent(href) ? 'page' : undefined"
                        class="flex min-h-10 items-center gap-3 rounded-md px-3 text-sm text-muted hover:bg-line hover:text-ink aria-[current=page]:bg-line aria-[current=page]:font-medium aria-[current=page]:text-ink"
                    >
                        <component :is="icon" aria-hidden="true" class="size-4 shrink-0" />
                        <span class="truncate" :class="{ 'lg:sr-only': collapsed }">{{ t(label) }}</span>
                    </Link>
                </div>
            </nav>

            <div v-if="page.props.auth" class="grid gap-2 border-t border-line pt-3">
                <div class="flex items-center gap-3 px-1" :class="{ 'lg:hidden': collapsed }">
                    <Avatar :name="page.props.auth.name" />
                    <div class="min-w-0 text-sm leading-tight">
                        <p class="truncate font-medium">{{ page.props.auth.name }}</p>
                        <p class="truncate text-xs text-muted">{{ page.props.auth.email }}</p>
                    </div>
                </div>
                <div class="flex items-center justify-between">
                    <div :class="{ 'lg:hidden': collapsed }"><ThemeSwitch /></div>
                    <Link
                        href="/logout"
                        method="post"
                        as="button"
                        :aria-label="t('Cerrar sesión')"
                        :title="t('Cerrar sesión')"
                        :class="iconButton"
                    >
                        <LogOut aria-hidden="true" class="size-4" />
                    </Link>
                </div>
            </div>
        </aside>

        <div class="min-w-0 flex-1">
            <header class="sticky top-0 z-20 flex items-center gap-2 border-b border-line bg-canvas px-4 py-2">
                <button
                    type="button"
                    :aria-label="t('Abrir menú')"
                    :class="iconButton"
                    class="lg:hidden"
                    @click="open = true"
                >
                    <Menu aria-hidden="true" class="size-5" />
                </button>
                <button
                    type="button"
                    :aria-label="t('Contraer menú')"
                    :aria-pressed="collapsed"
                    :class="iconButton"
                    class="hidden lg:inline-flex"
                    @click="toggleSidebar"
                >
                    <PanelLeft aria-hidden="true" class="size-4" />
                </button>
                <Spotlight :items="items" />
                <div class="ml-auto flex items-center gap-2">
                    <NotificationBell v-if="page.props.bell" :bell="page.props.bell" />
                </div>
            </header>

            <main id="contenido" tabindex="-1" class="mx-auto grid max-w-6xl gap-6 p-4 outline-none md:p-8">
                <div class="flex flex-wrap items-center justify-between gap-3">
                    <h1 class="text-2xl font-semibold text-balance">{{ title }}</h1>
                    <slot name="actions" />
                </div>
                <slot />
            </main>
        </div>

        <Toast />
    </div>
</template>
