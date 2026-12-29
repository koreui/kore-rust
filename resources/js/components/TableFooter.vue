<script setup lang="ts">
import { router } from '@inertiajs/vue3';
import { useId } from 'vue';
import Pagination from '@/components/Pagination.vue';
import { useT } from '@/lib/t';
import type { Paginated } from '@/types';

defineProps<{ page: Paginated<unknown> }>();

/** Las de `core::tables`. */
const pageSizes = [10, 25, 50, 100];

const t = useT();
const id = useId();

function resize(event: Event) {
    const url = new URL(window.location.href);
    url.searchParams.set('per_page', (event.target as HTMLSelectElement).value);
    url.searchParams.delete('page');
    router.get(url.pathname + url.search, {}, { preserveScroll: true, preserveState: true });
}
</script>

<template>
    <div v-if="page.total > 0" class="flex flex-wrap items-center justify-between gap-4 text-sm text-muted">
        <p>
            {{
                t('Mostrando :from a :to de :total resultados', {
                    from: page.from ?? 0,
                    to: page.to ?? 0,
                    total: page.total,
                })
            }}
        </p>

        <div class="flex items-center gap-2">
            <label :for="id">{{ t('Por página') }}</label>
            <select
                :id="id"
                :value="page.per_page"
                class="min-h-10 rounded-md border border-line bg-surface px-2 text-ink"
                @change="resize"
            >
                <option v-for="rows in pageSizes" :key="rows" :value="rows">{{ rows }}</option>
            </select>
        </div>

        <Pagination :links="page.links" />
    </div>
</template>
