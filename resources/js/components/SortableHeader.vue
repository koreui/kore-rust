<script setup lang="ts">
import { Link } from '@inertiajs/vue3';
import { ArrowDown, ArrowUp } from '@lucide/vue';
import { computed } from 'vue';

interface Props {
    href: string;
    label: string;
    sort: string;
    current: string;
    ascending: boolean;
    /** Los filtros activos, para no perderlos al reordenar. */
    query: Record<string, string | null | undefined>;
}

const { sort, current, ascending, query } = defineProps<Props>();

const active = computed(() => current === sort);
const data = computed(() => ({
    ...Object.fromEntries(Object.entries(query).filter(([, value]) => value)),
    sort,
    ascending: String(active.value && !ascending),
}));
</script>

<template>
    <th
        scope="col"
        :aria-sort="active ? (ascending ? 'ascending' : 'descending') : undefined"
        class="px-4 py-3 font-medium"
    >
        <Link
            :href="href"
            :data="data"
            preserve-scroll
            class="inline-flex items-center gap-1 whitespace-nowrap hover:text-ink"
        >
            {{ label }}
            <component :is="ascending ? ArrowUp : ArrowDown" v-if="active" aria-hidden="true" class="size-3.5" />
        </Link>
    </th>
</template>
