<script setup lang="ts">
import { router } from '@inertiajs/vue3';
import { KoreAlert, KoreBadge, KoreButton, KoreEmptyState } from '@kore-ui/vue';
import { visitAsync } from '@kore-ui/vue/inertia';
import { Check, LogIn, UserRoundSearch } from '@lucide/vue';
import PageHeader from '@/components/PageHeader.vue';
import AppLayout from '@/layouts/AppLayout.vue';
import { useT } from '@/lib/t';

defineOptions({ layout: AppLayout });

interface Account {
    id: number;
    name: string;
    email: string;
    is_current: boolean;
}

defineProps<{ accounts: Record<string, Account[]> }>();

const t = useT();

function switchTo(id: number) {
    return visitAsync((visit) => router.post(`/dev/switch-account/${id}`, {}, visit));
}
</script>

<template>
    <PageHeader :title="t('Cambiar de cuenta')" />

    <KoreAlert
        type="warning"
        title-as="h2"
        :title="t('Atajo de desarrollo')"
        :description="
            t('Esta pantalla sólo existe con APP_ENV=local. Entrar cambia tu sesión por la de la cuenta elegida.')
        "
    />

    <div class="mt-6 rounded-2xl border border-kore-border bg-kore-surface p-6">
        <h2 class="text-lg font-semibold tracking-tight">{{ t('Cuentas de demostración') }}</h2>
        <p class="mt-1 text-sm text-kore-muted-fg">
            {{
                t(
                    'Sólo se listan las cuentas de un dominio reservado (.test, example.com…), que son las que siembran los seeders.',
                )
            }}
        </p>

        <div v-for="(items, role) in accounts" :key="role" class="mt-6">
            <div class="flex items-center gap-2">
                <KoreBadge :label="t(role)" color="secondary" size="sm" />
                <span class="text-xs text-kore-muted-fg">{{ items.length }}</span>
            </div>

            <ul class="mt-3 divide-y divide-kore-border rounded-xl border border-kore-border">
                <li
                    v-for="{ id, name, email, is_current } in items"
                    :key="id"
                    class="flex flex-wrap items-center justify-between gap-3 px-4 py-3"
                >
                    <div class="min-w-0">
                        <p class="truncate font-medium">{{ name }}</p>
                        <p class="truncate font-mono text-xs text-kore-muted-fg">{{ email }}</p>
                    </div>

                    <KoreBadge v-if="is_current" :label="t('Sesión actual')" color="success" size="sm" :icon="Check" />
                    <KoreButton
                        v-else
                        size="sm"
                        variant="outline"
                        :icon="LogIn"
                        :label="t('Entrar')"
                        :aria-label="t('Entrar como :name', { name })"
                        :action="() => switchTo(id)"
                    />
                </li>
            </ul>
        </div>

        <div v-if="Object.keys(accounts).length === 0" class="mt-6">
            <KoreEmptyState
                title-as="h3"
                :icon="UserRoundSearch"
                :title="t('No hay cuentas de demostración')"
                :description="t('Créalas con `laravel db:seed`.')"
            />
        </div>
    </div>
</template>
