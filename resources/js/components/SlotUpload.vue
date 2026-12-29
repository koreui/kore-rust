<script setup lang="ts">
import { router, useForm } from '@inertiajs/vue3';
import { computed, ref, useId, useTemplateRef } from 'vue';
import Button from '@/components/Button.vue';
import ConfirmDialog from '@/components/ConfirmDialog.vue';
import { useT } from '@/lib/t';
import type { CurrentFile } from '@/types';

/** Va fuera del `<form>` de la pantalla: guardar el archivo y guardar el formulario son dos cosas. */
interface Props {
    /** `POST` sube una versión nueva en el campo `file`; `DELETE` archiva la vigente. */
    action: string;
    current: CurrentFile | null;
    label: string;
    hint?: string;
    accept?: string;
    maxKilobytes?: number;
}

const { action, hint, maxKilobytes } = defineProps<Props>();

const t = useT();
const id = useId();
const input = useTemplateRef('input');
const confirming = ref(false);
const form = useForm<{ file: File | null }>({ file: null });
const note = computed(() => form.errors.file ?? hint);

function readableSize(bytes: number) {
    return bytes < 1024 * 1024
        ? `${Math.max(1, Math.round(bytes / 1024))} KB`
        : `${(bytes / 1024 / 1024).toFixed(1)} MB`;
}

function choose(event: Event) {
    const file = (event.target as HTMLInputElement).files?.[0] ?? null;

    form.clearErrors();

    if (file && maxKilobytes && file.size > maxKilobytes * 1024) {
        clear();
        form.setError('file', t('El archivo supera el máximo de :size MB.', { size: maxKilobytes / 1024 }));

        return;
    }

    form.file = file;
}

function clear() {
    form.reset();

    if (input.value) {
        input.value.value = '';
    }
}
</script>

<template>
    <section :aria-label="label" class="grid gap-3">
        <div v-if="current" class="flex items-center gap-3 rounded-md border border-line bg-surface p-3">
            <img v-if="current.url" :src="current.url" alt="" class="size-14 shrink-0 rounded-md object-cover" />
            <div class="min-w-0 flex-1 text-sm">
                <p class="truncate font-medium">{{ current.name }}</p>
                <p class="text-muted">{{ readableSize(current.size) }}</p>
            </div>
            <Button variant="danger" @click="confirming = true">{{ t('Quitar') }}</Button>
        </div>

        <div class="grid gap-1.5">
            <label :for="id" class="text-sm font-medium">
                {{ current ? t('Sustituir por otro archivo') : label }}
            </label>
            <div class="flex flex-wrap items-center gap-3">
                <input
                    :id="id"
                    ref="input"
                    type="file"
                    :accept="accept"
                    :disabled="form.processing"
                    :aria-invalid="form.errors.file ? true : undefined"
                    :aria-describedby="note ? `${id}-note` : undefined"
                    class="min-w-0 flex-1 text-sm file:mr-3 file:min-h-10 file:cursor-pointer file:rounded-md file:border file:border-solid file:border-line file:bg-surface file:px-4 file:font-medium file:text-ink"
                    @change="choose"
                />
                <Button
                    variant="secondary"
                    :disabled="form.processing || !form.file"
                    @click="form.post(action, { preserveScroll: true, onSuccess: clear })"
                >
                    {{ t('Guardar archivo') }}
                </Button>
            </div>
            <progress
                v-if="form.progress"
                :aria-label="label"
                :value="form.progress.percentage ?? 0"
                :max="100"
                class="h-1 w-full"
            />
            <p v-if="note" :id="`${id}-note`" class="text-sm" :class="form.errors.file ? 'text-danger' : 'text-muted'">
                {{ note }}
            </p>
        </div>

        <ConfirmDialog
            :open="confirming"
            :title="t('¿Quitar este archivo?')"
            :description="t('Deja de mostrarse, pero se conserva en el historial.')"
            :confirm-label="t('Quitar')"
            @confirm="router.delete(action, { preserveScroll: true })"
            @close="confirming = false"
        />
    </section>
</template>
