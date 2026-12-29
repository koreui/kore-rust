<script setup lang="ts">
import { router, useForm } from '@inertiajs/vue3';
import { KoreButton, KoreUpload, useConfirm } from '@kore-ui/vue';
import { visitAsync } from '@kore-ui/vue/inertia';
import { Upload } from '@lucide/vue';
import { useT } from '@/lib/t';
import type { CurrentFile } from '@/types';

/** Se guarda aparte: puede ir dentro del `<form>` de una pantalla sin enviarlo. */
interface Props {
    /** `POST` sube una versión nueva en el campo `file`; `DELETE` archiva la vigente. */
    action: string;
    current: CurrentFile | null;
    label: string;
    hint?: string;
    accept?: string;
    maxKilobytes?: number;
    /** El texto del botón. */
    saveLabel?: string;
}

const { action } = defineProps<Props>();

const t = useT();
const confirm = useConfirm();
const form = useForm<{ file: File | null }>({ file: null });

async function remove() {
    const removed = await confirm({
        title: t('¿Quitar este archivo?'),
        description: t('Deja de mostrarse, pero se conserva en el historial.'),
        type: 'destructive',
        confirmText: t('Quitar'),
        onConfirm: () => visitAsync((visit) => router.delete(action, { preserveScroll: true, ...visit })),
    });

    // Sin esto, `KoreUpload` anunciaría que se ha quitado.
    if (!removed) {
        throw new DOMException('', 'AbortError');
    }
}

function save() {
    form.post(action, { preserveScroll: true, onSuccess: () => form.reset() });
}
</script>

<template>
    <div class="space-y-3">
        <KoreUpload
            v-if="current"
            static
            :label="label"
            :existing="[{ name: current.name, size: current.size, url: current.url ?? undefined }]"
            :remove-existing="remove"
        />

        <KoreUpload
            v-model="form.file"
            name="file"
            :label="current ? t('Sustituir por otro archivo') : label"
            :hint="hint"
            :accept="accept"
            :max-size="maxKilobytes && maxKilobytes / 1024"
            :disabled="form.processing"
            :error="form.errors.file"
            :progress="form.progress?.percentage"
            @update:model-value="form.clearErrors()"
        />

        <div class="flex justify-end">
            <KoreButton
                variant="outline"
                :icon="Upload"
                :label="saveLabel ?? t('Guardar archivo')"
                :loading="form.processing"
                :disabled="!form.file"
                @click="save"
            />
        </div>
    </div>
</template>
