<script setup lang="ts">
import { Link, router, usePage } from '@inertiajs/vue3';
import Badge from '@/components/Badge.vue';
import Button from '@/components/Button.vue';
import EmptyState from '@/components/EmptyState.vue';
import Pagination from '@/components/Pagination.vue';
import SelectField from '@/components/SelectField.vue';
import ToggleSwitch from '@/components/ToggleSwitch.vue';
import AppLayout from '@/layouts/AppLayout.vue';
import { buttonClass } from '@/lib/button';
import { useRelativeTime } from '@/lib/dates';
import { useT } from '@/lib/t';
import type { Choice, Paginated } from '@/types';
import type { NotificationCategory } from '@/types/generated/NotificationCategory';
import type { Notice } from '@/types/inertia';

interface Filters {
    category: NotificationCategory | null;
    unread: boolean;
}

interface Props {
    notifications: Paginated<Notice>;
    filters: Filters;
    categories: Choice<NotificationCategory>[];
}

defineProps<Props>();

const page = usePage();
const t = useT();
const relativeTime = useRelativeTime();

function filter({ category, unread }: Filters) {
    router.get(
        '/notifications',
        { ...(category ? { category } : {}), ...(unread ? { unread: '1' } : {}) },
        { preserveState: true, preserveScroll: true, replace: true },
    );
}

function read(path: string) {
    router.post(`/notifications/${path}`, {}, { preserveScroll: true });
}
</script>

<template>
    <AppLayout :title="t('Notificaciones')">
        <template #actions>
            <Link href="/notifications/preferences" :class="buttonClass('secondary')">{{ t('Preferencias') }}</Link>
        </template>

        <div class="flex flex-wrap items-end justify-between gap-4">
            <div class="flex flex-wrap items-end gap-4">
                <SelectField
                    :label="t('Categoría')"
                    :model-value="filters.category ?? ''"
                    @update:model-value="filter({ ...filters, category: $event || null })"
                >
                    <option value="">{{ t('Todas las categorías') }}</option>
                    <option v-for="{ value, label } in categories" :key="value" :value="value">{{ t(label) }}</option>
                </SelectField>
                <div class="flex min-h-10 items-center gap-2 text-sm">
                    <ToggleSwitch
                        :label="t('Sólo sin leer')"
                        :model-value="filters.unread"
                        @update:model-value="filter({ ...filters, unread: $event })"
                    />
                    <span aria-hidden="true">{{ t('Sólo sin leer') }}</span>
                </div>
            </div>
            <Button v-if="page.props.bell && page.props.bell.unread > 0" variant="secondary" @click="read('read-all')">
                {{ t('Marcar todas como leídas') }}
            </Button>
        </div>

        <EmptyState v-if="notifications.data.length === 0" :title="t('Sin notificaciones')">
            {{
                filters.unread || filters.category
                    ? t('No hay notificaciones con estos filtros.')
                    : t('Todavía no tienes notificaciones.')
            }}
        </EmptyState>
        <ul v-else class="grid gap-2">
            <li
                v-for="notice in notifications.data"
                :key="notice.id"
                class="flex flex-wrap items-start justify-between gap-3 rounded-lg border bg-surface p-4"
                :class="notice.unread ? 'border-accent' : 'border-line'"
            >
                <div class="grid min-w-0 flex-1 basis-60 gap-1">
                    <div class="flex flex-wrap items-center gap-2">
                        <h2 class="font-medium break-words">{{ notice.title }}</h2>
                        <Badge>{{ notice.category }}</Badge>
                        <Badge v-if="notice.unread" color="accent">{{ t('Sin leer') }}</Badge>
                    </div>
                    <p class="text-sm break-words text-muted">{{ notice.body }}</p>
                    <time :datetime="notice.created_at" class="text-xs text-muted">
                        {{ relativeTime(notice.created_at) }}
                    </time>
                </div>
                <div class="flex flex-wrap gap-2">
                    <a v-if="notice.url" :href="notice.url" :class="buttonClass('secondary')">{{ t('Abrir') }}</a>
                    <Button v-if="notice.unread" variant="secondary" @click="read(`${notice.id}/read`)">
                        {{ t('Marcar leída') }}
                    </Button>
                </div>
            </li>
        </ul>

        <Pagination :links="notifications.links" />
    </AppLayout>
</template>
