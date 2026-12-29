<script setup lang="ts">
import { router } from '@inertiajs/vue3';
import { Search } from '@lucide/vue';
import { computed, onBeforeUnmount, onMounted, ref, useTemplateRef } from 'vue';
import type { NavigationItem } from '@/lib/navigation';
import { useT } from '@/lib/t';

const { items } = defineProps<{ items: NavigationItem[] }>();

const t = useT();
const dialog = useTemplateRef('dialog');
const query = ref('');
const selected = ref(0);
const matches = computed(() =>
    items.filter(({ label }) => t(label).toLowerCase().includes(query.value.trim().toLowerCase())),
);

function openWithShortcut(event: KeyboardEvent) {
    if ((event.metaKey || event.ctrlKey) && event.key.toLowerCase() === 'k') {
        event.preventDefault();
        dialog.value?.showModal();
    }
}

onMounted(() => document.addEventListener('keydown', openWithShortcut));
onBeforeUnmount(() => document.removeEventListener('keydown', openWithShortcut));

function search(event: Event) {
    query.value = (event.target as HTMLInputElement).value;
    selected.value = 0;
}

function move(step: number) {
    const { length } = matches.value;
    selected.value = (selected.value + step + length) % Math.max(length, 1);
}

function visit(item: NavigationItem | undefined) {
    if (item) {
        dialog.value?.close();
        router.visit(item.href);
    }
}

function reset() {
    query.value = '';
    selected.value = 0;
}
</script>

<template>
    <button
        type="button"
        class="flex min-h-10 w-full max-w-72 cursor-pointer items-center gap-2 rounded-md border border-line bg-surface px-3 text-sm text-muted hover:border-muted"
        @click="dialog?.showModal()"
    >
        <Search aria-hidden="true" class="size-4" />
        <span class="flex-1 text-left">{{ t('Buscar...') }}</span>
        <kbd class="hidden font-sans text-xs sm:inline">⌘K</kbd>
    </button>

    <dialog
        ref="dialog"
        :aria-label="t('Buscar...')"
        class="mx-auto mt-[15vh] w-full max-w-lg rounded-lg border border-line bg-surface p-2 text-ink backdrop:bg-black/50"
        @close="reset"
    >
        <input
            :aria-label="t('Buscar...')"
            :placeholder="t('Buscar...')"
            :value="query"
            class="min-h-11 w-full bg-transparent px-3 text-sm outline-none"
            @input="search"
            @keydown.down.prevent="move(1)"
            @keydown.up.prevent="move(-1)"
            @keydown.enter="visit(matches[selected])"
        />
        <ul class="border-t border-line pt-2">
            <li v-for="(item, index) in matches" :key="item.href">
                <button
                    type="button"
                    class="flex min-h-10 w-full cursor-pointer items-center gap-3 rounded-md px-3 text-left text-sm hover:bg-line"
                    :class="{ 'bg-line': index === selected }"
                    @click="visit(item)"
                >
                    <component :is="item.icon" aria-hidden="true" class="size-4 text-muted" />
                    {{ t(item.label) }}
                </button>
            </li>
            <li v-if="matches.length === 0" class="px-3 py-4 text-sm text-muted">{{ t('No hay resultados.') }}</li>
        </ul>
    </dialog>
</template>
