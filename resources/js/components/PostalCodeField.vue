<script setup lang="ts">
import { KoreInput, KoreSelect } from '@kore-ui/vue';
import { computed, onBeforeUnmount, ref, shallowRef } from 'vue';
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
const settlement = ref<string | null>(null);
const error = ref<string>();
const settlements = computed(() =>
    (found.value?.settlements ?? []).map(({ name, type }) => ({
        value: name,
        label: type ? `${name} (${type})` : name,
    })),
);
let request: AbortController | undefined;

onBeforeUnmount(() => request?.abort());

async function lookup(typed: string) {
    const code = typed.trim();

    // Las colonias del código anterior desaparecen antes de consultar el nuevo.
    request?.abort();
    postalCode.value = code;
    found.value = null;
    settlement.value = null;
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
        settlement.value = only;
        emit('resolved', { ...data, settlement: only });
    } catch {
        if (!controller.signal.aborted) {
            error.value = t('No se pudo consultar el código postal. Inténtalo de nuevo.');
        }
    }
}

function select(name: string | null | undefined) {
    settlement.value = name || null;
    emit('settlementSelected', settlement.value);
}
</script>

<template>
    <div class="grid gap-4 sm:grid-cols-2">
        <KoreInput
            :model-value="postalCode"
            :label="t('Código postal')"
            placeholder="01000"
            inputmode="numeric"
            :maxlength="5"
            autocomplete="postal-code"
            :error="error"
            @update:model-value="lookup(String($event ?? ''))"
        />

        <KoreSelect
            :model-value="settlement"
            native
            :label="t('Colonia')"
            :options="settlements"
            :placeholder="t('Elige una colonia')"
            :disabled="!found"
            @update:model-value="select"
        />

        <div v-if="found" class="text-sm text-kore-muted-fg sm:col-span-2">
            <p>
                <span class="font-medium text-kore-fg">{{ t('Municipio') }}:</span>
                {{ found.municipality }}
            </p>
            <p>
                <span class="font-medium text-kore-fg">{{ t('Entidad federativa') }}:</span>
                {{ found.state.name }}
            </p>
            <p v-if="found.city">
                <span class="font-medium text-kore-fg">{{ t('Ciudad') }}:</span>
                {{ found.city }}
            </p>
        </div>
    </div>
</template>
