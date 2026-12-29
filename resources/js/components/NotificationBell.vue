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
            class="relative cursor-pointer rounded-kore-md p-2 text-kore-muted-fg transition-colors hover:bg-kore-muted hover:text-kore-fg focus-visible:ring-2 focus-visible:ring-kore-ring/50 focus-visible:outline-none"
            @click="open = !open"
        >
            <BellIcon aria-hidden="true" class="size-5" />
            <span
                v-if="current.unread > 0"
                aria-hidden="true"
                class="absolute -top-0.5 -right-0.5 flex h-4 min-w-4 items-center justify-center rounded-full bg-kore-destructive px-1 text-[10px] leading-none font-bold text-kore-destructive-fg"
            >
                {{ current.unread > 9 ? '9+' : current.unread }}
            </span>
        </button>

        <section
            id="notificaciones"
            :hidden="!open"
            :aria-label="t('Notificaciones')"
            class="absolute right-0 z-50 mt-2 w-80 max-w-[calc(100vw-2rem)] origin-top-right overflow-hidden rounded-kore-lg border border-kore-border bg-kore-surface shadow-lg transition-[opacity,scale] duration-150 starting:scale-95 starting:opacity-0"
        >
            <div class="flex items-center justify-between gap-2 border-b border-kore-border px-4 py-2.5">
                <p class="text-sm font-semibold text-kore-fg">{{ t('Notificaciones') }}</p>
                <button
                    v-if="current.unread > 0"
                    type="button"
                    class="cursor-pointer text-xs text-kore-primary-text hover:underline"
                    @click="readAll"
                >
                    {{ t('Marcar todas') }}
                </button>
            </div>

            <p v-if="current.latest.length === 0" class="px-4 py-6 text-center text-sm text-kore-muted-fg">
                {{ t('Sin notificaciones.') }}
            </p>
            <ul v-else class="max-h-80 divide-y divide-kore-border/60 overflow-y-auto">
                <li v-for="notice in current.latest" :key="notice.id" :class="{ 'bg-kore-primary/5': notice.unread }">
                    <a
                        :href="notice.url ?? '/notifications'"
                        class="flex gap-3 px-4 py-3 transition-colors hover:bg-kore-muted"
                    >
                        <span class="grid min-w-0 flex-1">
                            <span class="truncate text-sm font-medium text-kore-fg">{{ notice.title }}</span>
                            <span class="line-clamp-2 text-xs text-kore-muted-fg">{{ notice.body }}</span>
                            <span class="mt-0.5 text-[11px] text-kore-muted-fg">
                                {{ notice.category }} · {{ relativeTime(notice.created_at) }}
                            </span>
                        </span>
                        <span v-if="notice.unread" class="mt-1.5 size-2 shrink-0 rounded-full bg-kore-primary">
                            <span class="sr-only">{{ t('Sin leer') }}</span>
                        </span>
                    </a>
                </li>
            </ul>

            <Link
                href="/notifications"
                class="block border-t border-kore-border px-4 py-2.5 text-center text-sm text-kore-primary-text hover:bg-kore-muted"
            >
                {{ t('Ver todas') }}
            </Link>
        </section>
    </div>
</template>
