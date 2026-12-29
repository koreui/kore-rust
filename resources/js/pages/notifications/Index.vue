<script setup lang="ts">
import { Link, router, usePage } from '@inertiajs/vue3';
import { KoreBadge, KoreButton, KoreCard, KoreEmptyState, KorePagination, KoreSelect, KoreToggle } from '@kore-ui/vue';
import { visitAsync } from '@kore-ui/vue/inertia';
import { ArrowRight, BellOff, Check, CheckCheck, Settings } from '@lucide/vue';
import { computed } from 'vue';
import PageHeader from '@/components/PageHeader.vue';
import AppLayout from '@/layouts/AppLayout.vue';
import { useRelativeTime } from '@/lib/dates';
import { useT } from '@/lib/t';
import type { Choice, Paginated } from '@/types';
import type { NotificationCategory } from '@/types/generated/NotificationCategory';
import type { Notice } from '@/types/inertia';

defineOptions({ layout: AppLayout });

interface Filters {
    category: NotificationCategory | null;
    unread: boolean;
}

interface Props {
    notifications: Paginated<Notice>;
    filters: Filters;
    categories: Choice<NotificationCategory>[];
}

const { categories } = defineProps<Props>();

const page = usePage();
const t = useT();
const relativeTime = useRelativeTime();
const options = computed(() => [
    { value: '', label: t('Todas las categorías') },
    ...categories.map(({ value, label }) => ({ value, label: t(label) })),
]);

function filter({ category, unread }: Filters) {
    router.get(
        '/notifications',
        { ...(category ? { category } : {}), ...(unread ? { unread: '1' } : {}) },
        { preserveState: true, preserveScroll: true, replace: true },
    );
}

function read(path: string) {
    return visitAsync((visit) => router.post(`/notifications/${path}`, {}, { preserveScroll: true, ...visit }));
}
</script>

<template>
    <PageHeader :title="t('Notificaciones')">
        <KoreButton
            :as="Link"
            href="/notifications/preferences"
            :label="t('Preferencias')"
            :icon="Settings"
            variant="outline"
        />
    </PageHeader>

    <div class="space-y-4">
        <div class="flex flex-wrap items-end justify-between gap-3">
            <div class="flex flex-wrap items-end gap-3">
                <KoreSelect
                    name="category"
                    class="min-w-52"
                    :label="t('Categoría')"
                    :options="options"
                    :model-value="filters.category ?? ''"
                    @update:model-value="
                        filter({
                            ...filters,
                            category: categories.find(({ value }) => value === $event)?.value ?? null,
                        })
                    "
                />
                <div class="pb-1">
                    <KoreToggle
                        name="unread"
                        :label="t('Sólo sin leer')"
                        :model-value="filters.unread"
                        @update:model-value="filter({ ...filters, unread: $event === true })"
                    />
                </div>
            </div>
            <KoreButton
                v-if="page.props.bell && page.props.bell.unread > 0"
                size="sm"
                variant="outline"
                :icon="CheckCheck"
                :label="t('Marcar todas como leídas')"
                :action="() => read('read-all')"
            />
        </div>

        <KoreCard v-if="notifications.data.length === 0">
            <KoreEmptyState
                :icon="BellOff"
                title-as="h2"
                :title="t('Sin notificaciones')"
                :description="
                    filters.unread || filters.category
                        ? t('No hay notificaciones con estos filtros.')
                        : t('Todavía no tienes notificaciones.')
                "
            />
        </KoreCard>
        <ul v-else class="space-y-2">
            <li
                v-for="notice in notifications.data"
                :key="notice.id"
                class="flex items-start gap-3 rounded-kore-lg border p-4 transition-colors"
                :class="
                    notice.unread ? 'border-kore-primary/30 bg-kore-primary/5' : 'border-kore-border bg-kore-surface'
                "
            >
                <div class="min-w-0 flex-1 space-y-1">
                    <div class="flex flex-wrap items-center gap-2">
                        <h2 class="min-w-0 font-medium break-words text-kore-fg">{{ notice.title }}</h2>
                        <KoreBadge :label="notice.category" color="secondary" size="sm" />
                        <span v-if="notice.unread" class="size-2 rounded-full bg-kore-primary" :title="t('Sin leer')">
                            <span class="sr-only">{{ t('Sin leer') }}</span>
                        </span>
                    </div>

                    <p class="text-sm break-words text-kore-muted-fg">{{ notice.body }}</p>
                    <p class="text-xs text-kore-muted-fg">
                        <time :datetime="notice.created_at">{{ relativeTime(notice.created_at) }}</time>
                    </p>
                </div>

                <div class="flex shrink-0 items-center gap-1">
                    <KoreButton
                        v-if="notice.url"
                        :href="notice.url"
                        :label="t('Abrir')"
                        :icon="ArrowRight"
                        variant="ghost"
                        size="sm"
                    />
                    <KoreButton
                        v-if="notice.unread"
                        :label="t('Marcar leída')"
                        :icon="Check"
                        variant="ghost"
                        size="sm"
                        :action="() => read(`${notice.id}/read`)"
                    />
                </div>
            </li>
        </ul>

        <KorePagination
            v-if="notifications.total > notifications.per_page"
            :paginator="notifications"
            :link-props="{ preserveScroll: true }"
            info
        />
    </div>
</template>
