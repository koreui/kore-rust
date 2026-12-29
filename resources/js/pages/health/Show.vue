<script setup lang="ts">
import { Link } from '@inertiajs/vue3';
import { KoreBadge, KoreButton, KoreCard, KoreEmptyState } from '@kore-ui/vue';
import { Activity, RefreshCw } from '@lucide/vue';
import PageHeader from '@/components/PageHeader.vue';
import AppLayout from '@/layouts/AppLayout.vue';
import { useDateTime } from '@/lib/dates';
import { useT } from '@/lib/t';

defineOptions({ layout: AppLayout });

/** `HealthStatus`, de `kore-health-rust`. */
type HealthStatus = 'ok' | 'warning' | 'failed' | 'crashed';

interface Result {
    check_name: string;
    check_label: string;
    status: HealthStatus;
    short_summary: string;
    notification_message: string;
}

const statuses: Record<HealthStatus, { color: 'success' | 'warning' | 'destructive'; label: string }> = {
    ok: { color: 'success', label: 'Correcto' },
    warning: { color: 'warning', label: 'Atención' },
    failed: { color: 'destructive', label: 'Falla' },
    crashed: { color: 'destructive', label: 'Error' },
};

defineProps<{ results: Result[]; finished_at: string | null }>();

const t = useT();
const dateTime = useDateTime();
</script>

<template>
    <PageHeader :title="t('Salud del sistema')">
        <KoreButton
            :as="Link"
            href="/health?fresh=1"
            :label="t('Comprobar ahora')"
            :icon="RefreshCw"
            variant="outline"
        />
    </PageHeader>

    <KoreCard v-if="results.length === 0">
        <KoreEmptyState
            :icon="Activity"
            title-as="h2"
            :title="t('Todavía no hay resultados')"
            :description="t('Los guarda la agenda cada minuto.')"
        />
    </KoreCard>
    <div v-else class="space-y-4">
        <p class="text-sm text-kore-muted-fg">{{ t('Última comprobación: :date', { date: dateTime(finished_at) }) }}</p>
        <KoreCard :padding="false">
            <ul class="divide-y divide-kore-border">
                <li
                    v-for="result in results"
                    :key="result.check_name"
                    class="flex items-center justify-between gap-4 px-2 py-3"
                >
                    <div class="min-w-0">
                        <p class="font-medium text-kore-fg">{{ result.check_label }}</p>
                        <p class="text-sm break-words text-kore-muted-fg">
                            {{ result.notification_message || result.short_summary }}
                        </p>
                    </div>
                    <KoreBadge
                        class="shrink-0"
                        :label="t(statuses[result.status].label)"
                        :color="statuses[result.status].color"
                    />
                </li>
            </ul>
        </KoreCard>
    </div>
</template>
