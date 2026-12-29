<script setup lang="ts">
import { onMounted, useTemplateRef, watch } from 'vue';
import Button from '@/components/Button.vue';
import { useT } from '@/lib/t';

const { open } = defineProps<{ open: boolean; title: string; description?: string; confirmLabel: string }>();
const emit = defineEmits<{ confirm: []; close: [] }>();

const t = useT();
const dialog = useTemplateRef('dialog');

function sync() {
    if (open) {
        dialog.value?.showModal();
    } else {
        dialog.value?.close();
    }
}

onMounted(sync);
watch(() => open, sync, { flush: 'post' });

function confirm() {
    emit('confirm');
    emit('close');
}
</script>

<template>
    <dialog
        ref="dialog"
        :aria-label="title"
        class="m-auto w-full max-w-md rounded-lg border border-line bg-surface p-5 text-ink backdrop:bg-black/50"
        @close="emit('close')"
    >
        <h2 class="font-semibold">{{ title }}</h2>
        <p v-if="description" class="mt-2 text-sm text-muted">{{ description }}</p>
        <div class="mt-5 flex justify-end gap-3">
            <Button variant="secondary" @click="emit('close')">{{ t('Cancelar') }}</Button>
            <Button variant="danger" @click="confirm">{{ confirmLabel }}</Button>
        </div>
    </dialog>
</template>
