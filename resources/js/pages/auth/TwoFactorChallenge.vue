<script setup lang="ts">
import { useForm } from '@inertiajs/vue3';
import { KoreButton, KoreInput, KoreInputOtp, provideKoreErrors } from '@kore-ui/vue';
import { ref, useTemplateRef, watch } from 'vue';
import AuthCard from '@/components/AuthCard.vue';
import AuthLayout from '@/layouts/AuthLayout.vue';
import { useT } from '@/lib/t';

defineOptions({ layout: AuthLayout });

const t = useT();
const recovery = ref(false);
const field = useTemplateRef<{ focus: () => void }>('field');
/** El servidor recibe en `code` los dos: el de la aplicación y el de recuperación. */
const form = useForm({ code: '' });

// `autofocus` sólo actúa al cargar la página, y aquí se llega desde el login.
watch(field, (current) => current?.focus(), { flush: 'post' });

provideKoreErrors(() => form.errors);

function submit() {
    form.post('/two-factor-challenge', { onError: () => form.reset() });
}

function toggle() {
    form.reset();
    form.clearErrors();
    recovery.value = !recovery.value;
}
</script>

<template>
    <AuthCard
        plain
        :title="t('Verificación en dos pasos')"
        :description="
            recovery
                ? t('Ingresa uno de tus códigos de recuperación.')
                : t('Ingresa el código de tu app de autenticación.')
        "
    >
        <form class="space-y-4" @submit.prevent="submit">
            <KoreInput
                v-if="recovery"
                ref="field"
                v-model="form.code"
                name="code"
                :label="t('Código de recuperación')"
                autocomplete="off"
                required
            />
            <KoreInputOtp
                v-else
                ref="field"
                v-model="form.code"
                name="code"
                :aria-label="t('Código')"
                numeric
                required
            />

            <KoreButton type="submit" block :loading="form.processing" :label="t('Verificar')" />
        </form>

        <template #footer>
            <button
                type="button"
                class="block w-full cursor-pointer text-center text-sm font-medium text-kore-primary-text hover:underline"
                @click="toggle"
            >
                {{ recovery ? t('Usar app de autenticación') : t('Usar código de recuperación') }}
            </button>
        </template>
    </AuthCard>
</template>
