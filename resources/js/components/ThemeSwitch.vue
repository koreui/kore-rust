<script setup lang="ts">
import { Monitor, Moon, Sun } from '@lucide/vue';
import { ref } from 'vue';
import { useT } from '@/lib/t';

const options = [
    { value: 'light', label: 'Claro', icon: Sun },
    { value: 'dark', label: 'Oscuro', icon: Moon },
    { value: 'system', label: 'Sistema', icon: Monitor },
] as const;

type Theme = (typeof options)[number]['value'];

const t = useT();
const theme = ref<Theme>(current());

function current(): Theme {
    const stored = typeof localStorage === 'undefined' ? null : localStorage.getItem('theme');

    return stored === 'light' || stored === 'dark' ? stored : 'system';
}

function choose(value: Theme) {
    if (value === 'system') {
        localStorage.removeItem('theme');
    } else {
        localStorage.setItem('theme', value);
    }

    document.documentElement.style.colorScheme = value === 'system' ? '' : value;
    theme.value = value;
}
</script>

<template>
    <div role="group" :aria-label="t('Tema')" class="flex gap-1">
        <button
            v-for="{ value, label, icon } in options"
            :key="value"
            type="button"
            :title="t(label)"
            :aria-label="t(label)"
            :aria-pressed="theme === value"
            class="inline-flex size-9 cursor-pointer items-center justify-center rounded-md text-muted hover:text-ink aria-pressed:bg-line aria-pressed:text-ink"
            @click="choose(value)"
        >
            <component :is="icon" aria-hidden="true" class="size-4" />
        </button>
    </div>
</template>
