<!-- El marco de las pantallas con sesión. Persistente: el menú no se vuelve a montar al navegar. -->
<script setup lang="ts">
import { router, usePage } from '@inertiajs/vue3';
import {
    KoreAvatar,
    KoreConfirm,
    KoreKbd,
    KoreNavbar,
    KoreShell,
    KoreSidebar,
    KoreSidebarGroup,
    KoreSidebarItem,
    KoreSpotlight,
    KoreThemeSwitch,
    KoreToaster,
    useSpotlight,
    type KoreSpotlightItem,
} from '@kore-ui/vue';
import { useKoreFlash } from '@kore-ui/vue/inertia';
import { LogOut, Search } from '@lucide/vue';
import { computed } from 'vue';
import BrandLink from '@/components/BrandLink.vue';
import NotificationBell from '@/components/NotificationBell.vue';
import { navigation } from '@/lib/navigation';
import { useT } from '@/lib/t';
import { useCan } from '@/lib/use-can';

const page = usePage();
const t = useT();
const can = useCan();
const spotlight = useSpotlight();

useKoreFlash();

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
const entries = computed<KoreSpotlightItem[]>(() =>
    items.value.map(({ group, label, href, icon }) => ({ id: href, name: t(label), group: t(group), href, icon })),
);
</script>

<template>
    <KoreShell>
        <template #sidebar>
            <KoreSidebar>
                <template #header>
                    <BrandLink
                        href="/dashboard"
                        :name="page.props.name"
                        class="min-w-0"
                        label-class="kore-sidebar-label"
                    />
                </template>

                <KoreSidebarGroup
                    v-for="(group, index) in groups"
                    :key="group.name"
                    :label="t(group.name)"
                    :separator="index === 0 ? 'none' : 'line'"
                >
                    <KoreSidebarItem
                        v-for="{ href, label, icon } in group.items"
                        :key="href"
                        :label="t(label)"
                        :icon="icon"
                        :href="href"
                        :match="`${href}*`"
                    />
                </KoreSidebarGroup>

                <template v-if="page.props.auth" #footer>
                    <li class="kore-sidebar-link rounded-kore-md py-1.5">
                        <KoreAvatar :name="page.props.auth.name" size="sm" class="shrink-0" />
                        <div class="kore-sidebar-label min-w-0 flex-1 leading-tight">
                            <div class="truncate text-sm font-medium text-kore-fg">{{ page.props.auth.name }}</div>
                            <div class="truncate text-xs text-kore-muted-fg">{{ page.props.auth.email }}</div>
                        </div>
                    </li>
                    <li class="kore-sidebar-link py-0.5">
                        <div class="kore-sidebar-label flex-1"><KoreThemeSwitch size="sm" /></div>
                        <button
                            type="button"
                            class="inline-flex size-9 shrink-0 cursor-pointer items-center justify-center rounded-kore-md text-kore-muted-fg transition-colors hover:bg-kore-muted hover:text-kore-fg focus-visible:ring-2 focus-visible:ring-kore-ring/50 focus-visible:outline-none"
                            :aria-label="t('Cerrar sesión')"
                            :title="t('Cerrar sesión')"
                            @click="router.post('/logout')"
                        >
                            <LogOut aria-hidden="true" class="size-5" />
                        </button>
                    </li>
                </template>
            </KoreSidebar>
        </template>

        <template #navbar>
            <KoreNavbar>
                <template #start>
                    <button
                        type="button"
                        class="flex w-48 cursor-pointer items-center gap-2 rounded-lg border border-kore-border bg-kore-surface px-3 py-1.5 text-sm text-kore-muted-fg transition-colors hover:border-kore-primary/40 sm:w-64 lg:w-72"
                        @click="spotlight.open()"
                    >
                        <Search aria-hidden="true" class="size-4 shrink-0" />
                        <span class="flex-1 text-left">{{ t('Buscar...') }}</span>
                        <KoreKbd size="sm" class="hidden sm:inline-flex">⌘K</KoreKbd>
                    </button>
                </template>
                <template v-if="page.props.bell" #end>
                    <NotificationBell :bell="page.props.bell" />
                </template>
            </KoreNavbar>
        </template>

        <div class="p-6 md:p-8"><slot /></div>
    </KoreShell>

    <KoreToaster />
    <KoreConfirm />
    <KoreSpotlight :items="entries" />
</template>
