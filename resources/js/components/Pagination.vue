<script setup lang="ts">
import { Link } from '@inertiajs/vue3';
import { useT } from '@/lib/t';
import type { PageLink } from '@/types';

defineProps<{ links: PageLink[] }>();

const t = useT();
const item = 'inline-flex min-h-10 min-w-10 items-center justify-center rounded-md px-3 text-sm';

function text({ label }: PageLink) {
    return label.replace(/&laquo;|&raquo;/g, '').trim();
}
</script>

<template>
    <nav v-if="links.length > 3" :aria-label="t('Paginación')" class="flex flex-wrap gap-1">
        <template v-for="(link, index) in links" :key="index">
            <Link
                v-if="link.url"
                :href="link.url"
                preserve-scroll
                :aria-current="link.active ? 'page' : undefined"
                :class="[item, link.active ? 'bg-accent text-on-accent' : 'hover:bg-line']"
            >
                {{ text(link) }}
            </Link>
            <span v-else :class="item" class="text-muted">{{ text(link) }}</span>
        </template>
    </nav>
</template>
