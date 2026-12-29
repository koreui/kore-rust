<script setup lang="ts">
import { router } from '@inertiajs/vue3';
import { KoreBadge, KoreButton, KoreCard } from '@kore-ui/vue';
import { visitAsync } from '@kore-ui/vue/inertia';
import { Ban, CircleCheck } from '@lucide/vue';
import { useT } from '@/lib/t';
import type { AccountState } from '@/types';

const colors = { pending: 'warning', active: 'success', suspended: 'destructive' } as const;

const { userId } = defineProps<{ userId: number; status: AccountState }>();

const t = useT();

function change(status: 'active' | 'suspended') {
    return visitAsync((visit) => router.put(`/users/${userId}/status`, { status }, { preserveScroll: true, ...visit }));
}
</script>

<template>
    <KoreCard
        :title="t('Estado de la cuenta')"
        title-as="h2"
        :subtitle="t('Quien no está activo no puede usar la aplicación.')"
    >
        <div class="flex flex-wrap items-center justify-between gap-4">
            <KoreBadge :color="colors[status.value]" :label="t(status.label)" size="lg" />

            <p v-if="!status.can_change" class="text-sm text-kore-muted-fg">
                {{ t('No puedes cambiar el estado de tu propia cuenta.') }}
            </p>
            <KoreButton
                v-else-if="status.value === 'active'"
                :icon="Ban"
                color="destructive"
                variant="outline"
                :label="t('Suspender')"
                :action="() => change('suspended')"
            />
            <KoreButton v-else :icon="CircleCheck" :label="t('Activar')" :action="() => change('active')" />
        </div>
    </KoreCard>
</template>
