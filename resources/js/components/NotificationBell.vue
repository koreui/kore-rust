<script setup lang="ts">
import { Link, router } from '@inertiajs/vue3';
import { Bell as BellIcon } from '@lucide/vue';
import { onBeforeUnmount, onMounted, onWatcherCleanup, ref, useTemplateRef, watch } from 'vue';
import { useRelativeTime } from '@/lib/dates';
import { useT } from '@/lib/t';
import type { Bell } from '@/types/inertia';

/** Cada página trae los datos al día; entre una y otra se vuelven a pedir cada `poll_seconds`. */
const { bell } = defineProps<{ bell: Bell }>();

const t = useT();
const relativeTime = useRelativeTime();
const container = useTemplateRef('container');
const button = useTemplateRef('button');
const open = ref(false);
const current = ref(bell);

function poll(seconds: number) {
    const abort = new AbortController();
    const timer = setInterval(async () => {
        if (document.hidden) {
            return;
        }

        try {
            const response = await fetch('/notifications/bell', {
                headers: { accept: 'application/json' },
                signal: abort.signal,
            });

            if (response.ok) {
                current.value = await response.json();
            }
        } catch {
            // Sin red se queda lo último que se supo, y se reintenta en la siguiente vuelta...
        }
    }, seconds * 1000);

    return () => {
        abort.abort();
        clearInterval(timer);
    };
}

function closeOutside({ target }: Event) {
    if (!container.value?.contains(target as Node)) {
        open.value = false;
    }
}

function closeWithEscape({ key }: KeyboardEvent) {
    if (key === 'Escape' && open.value) {
        open.value = false;
        button.value?.focus();
    }
}

onMounted(() => {
    watch(
        () => bell,
        (fresh) => {
            current.value = fresh;

            if (fresh.poll_seconds > 0) {
                onWatcherCleanup(poll(fresh.poll_seconds));
            }
        },
        { immediate: true },
    );

    document.addEventListener('pointerdown', closeOutside);
    document.addEventListener('focusin', closeOutside);
    document.addEventListener('keydown', closeWithEscape);
});

onBeforeUnmount(() => {
    document.removeEventListener('pointerdown', closeOutside);
    document.removeEventListener('focusin', closeOutside);
    document.removeEventListener('keydown', closeWithEscape);
});

function readAll() {
    router.post('/notifications/read-all', {}, { preserveScroll: true, preserveState: true });
}
</script>

<template>
    <div ref="container" class="relative">
        <button
            ref="button"
            type="button"
            :aria-expanded="open"
            aria-controls="notificaciones"
            :aria-label="
                current.unread > 0
                    ? t('Notificaciones: :count sin leer', { count: current.unread })
                    : t('Notificaciones')
            "
            class="relative inline-flex size-10 cursor-pointer items-center justify-center rounded-md text-muted hover:bg-line hover:text-ink"
            @click="open = !open"
        >
            <BellIcon aria-hidden="true" class="size-5" />
            <span
                v-if="current.unread > 0"
                aria-hidden="true"
                class="absolute top-0.5 right-0.5 inline-flex h-4 min-w-4 items-center justify-center rounded-full bg-accent px-1 text-[0.625rem] font-semibold text-on-accent"
            >
                {{ current.unread > 9 ? '9+' : current.unread }}
            </span>
        </button>

        <section
            id="notificaciones"
            :hidden="!open"
            :aria-label="t('Notificaciones')"
            class="absolute right-0 z-30 mt-2 w-80 max-w-[calc(100vw-2rem)] overflow-hidden rounded-lg border border-line bg-surface shadow-lg"
        >
            <div class="flex min-h-11 items-center justify-between gap-2 border-b border-line px-4">
                <p class="text-sm font-semibold">{{ t('Notificaciones') }}</p>
                <button
                    v-if="current.unread > 0"
                    type="button"
                    class="min-h-10 cursor-pointer text-xs text-accent hover:underline"
                    @click="readAll"
                >
                    {{ t('Marcar todas') }}
                </button>
            </div>

            <p v-if="current.latest.length === 0" class="px-4 py-6 text-center text-sm text-muted">
                {{ t('Sin notificaciones.') }}
            </p>
            <ul v-else class="max-h-80 divide-y divide-line overflow-y-auto">
                <li v-for="notice in current.latest" :key="notice.id">
                    <a :href="notice.url ?? '/notifications'" class="flex items-start gap-3 px-4 py-3 hover:bg-line">
                        <span class="grid min-w-0 flex-1 gap-0.5">
                            <span class="truncate text-sm font-medium">{{ notice.title }}</span>
                            <span class="line-clamp-2 text-xs text-muted">{{ notice.body }}</span>
                            <span class="text-xs text-muted">
                                {{ notice.category }} · {{ relativeTime(notice.created_at) }}
                            </span>
                        </span>
                        <span v-if="notice.unread" class="mt-1.5 size-2 shrink-0 rounded-full bg-accent">
                            <span class="sr-only">{{ t('Sin leer') }}</span>
                        </span>
                    </a>
                </li>
            </ul>

            <Link
                href="/notifications"
                class="flex min-h-11 items-center justify-center border-t border-line text-sm text-accent hover:bg-line"
            >
                {{ t('Ver todas') }}
            </Link>
        </section>
    </div>
</template>
