<script setup lang="ts">
import { usePage } from '@inertiajs/vue3';
import { X } from '@lucide/vue';
import { computed, onMounted, onWatcherCleanup, ref, watch } from 'vue';
import { useT } from '@/lib/t';

/** Pinta `inertia::flash("toast", …)` y `inertia::flash("error", …)`. */
const t = useT();
const page = usePage();
const visible = ref(true);
const message = computed(() => page.flash.error ?? page.flash.toast);

onMounted(() => {
    watch(
        () => page.flash,
        (flash) => {
            visible.value = true;

            if (!flash.toast || flash.error) {
                return;
            }

            const timer = setTimeout(() => (visible.value = false), 5000);

            onWatcherCleanup(() => clearTimeout(timer));
        },
        { immediate: true },
    );
});
</script>

<template>
    <div
        v-if="message && visible"
        :role="page.flash.error ? 'alert' : 'status'"
        class="fixed right-4 bottom-4 left-4 z-50 flex items-center gap-3 rounded-md border border-line bg-surface px-4 py-3 text-sm shadow-lg sm:left-auto sm:max-w-sm"
    >
        <p :class="{ 'text-danger': page.flash.error }">{{ message }}</p>
        <button
            type="button"
            :aria-label="t('Cerrar aviso')"
            class="ml-auto cursor-pointer text-muted hover:text-ink"
            @click="visible = false"
        >
            <X aria-hidden="true" class="size-4" />
        </button>
    </div>
</template>
