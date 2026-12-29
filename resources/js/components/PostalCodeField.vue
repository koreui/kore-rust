<script setup lang="ts">
import { onBeforeUnmount, ref, shallowRef } from 'vue';
import SelectField from '@/components/SelectField.vue';
import TextField from '@/components/TextField.vue';
import { useT } from '@/lib/t';
import type { PostalCode } from '@/types';

/** Se pone dentro de un formulario de dirección. Necesita `MX_ENABLED` (`toggles.mx`). */
const emit = defineEmits<{
    /** El código se encontró. Con una sola colonia, `settlement` ya viene elegida. */
    resolved: [address: PostalCode & { settlement: string | null }];
    settlementSelected: [settlement: string | null];
}>();

const t = useT();
const postalCode = ref('');
const found = shallowRef<PostalCode | null>(null);
const settlement = ref('');
const error = ref<string>();
let request: AbortController | undefined;

onBeforeUnmount(() => request?.abort());

async function lookup(typed: string) {
    const code = typed.trim();

    // Las colonias del código anterior desaparecen antes de consultar el nuevo.
    request?.abort();
    postalCode.value = code;
    found.value = null;
    settlement.value = '';
    error.value = undefined;

    if (!/^\d{5}$/.test(code)) {
        return;
    }

    const controller = new AbortController();
    request = controller;

    try {
        const response = await fetch(`/mx/postal-codes/${code}`, {
            headers: { Accept: 'application/json' },
            signal: controller.signal,
        });

        if (response.status === 404) {
            error.value = t('Ese código postal no está en el catálogo.');
            return;
        }

        if (!response.ok) {
            throw new Error(`HTTP ${response.status}`);
        }

        const { data } = (await response.json()) as { data: PostalCode };
        const only = data.settlements.length === 1 ? data.settlements[0].name : null;

        found.value = data;
        settlement.value = only ?? '';
        emit('resolved', { ...data, settlement: only });
    } catch {
        if (!controller.signal.aborted) {
            error.value = t('No se pudo consultar el código postal. Inténtalo de nuevo.');
        }
    }
}

function select(name: string) {
    settlement.value = name;
    emit('settlementSelected', name || null);
}
</script>

<template>
    <div class="grid gap-4 sm:grid-cols-2">
        <TextField
            :label="t('Código postal')"
            :model-value="postalCode"
            placeholder="01000"
            inputmode="numeric"
            :maxlength="5"
            autocomplete="postal-code"
            :error="error"
            @update:model-value="lookup"
        />
        <SelectField :label="t('Colonia')" :model-value="settlement" :disabled="!found" @update:model-value="select">
            <option value="">{{ t('Elige una colonia') }}</option>
            <option v-for="{ name, type } in found?.settlements" :key="`${name}-${type}`" :value="name">
                {{ type ? `${name} (${type})` : name }}
            </option>
        </SelectField>

        <dl v-if="found" class="grid grid-cols-[auto_1fr] gap-x-2 text-sm text-muted sm:col-span-2">
            <dt class="font-medium text-ink">{{ t('Municipio') }}</dt>
            <dd>{{ found.municipality }}</dd>
            <dt class="font-medium text-ink">{{ t('Entidad federativa') }}</dt>
            <dd>{{ found.state.name }}</dd>
            <template v-if="found.city">
                <dt class="font-medium text-ink">{{ t('Ciudad') }}</dt>
                <dd>{{ found.city }}</dd>
            </template>
        </dl>
    </div>
</template>
