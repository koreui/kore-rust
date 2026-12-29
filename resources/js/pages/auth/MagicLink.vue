<script setup lang="ts">
import { Link, useForm } from '@inertiajs/vue3';
import { KoreButton, KoreInput, KoreInputOtp, provideKoreErrors } from '@kore-ui/vue';
import { computed, ref, useTemplateRef, watch } from 'vue';
import AuthCard from '@/components/AuthCard.vue';
import AuthLayout from '@/layouts/AuthLayout.vue';
import { useT } from '@/lib/t';

defineOptions({ layout: AuthLayout });

/** `email` llega cuando ya se pidió un código en esta sesión. */
const { email } = defineProps<{ email: string | null }>();

const t = useT();
const request = useForm({ email: email ?? '' });
const verification = useForm({ code: '' });
const changing = ref(false);
const otp = useTemplateRef('otp');
const sent = computed(() => email !== null && !changing.value);

// Ambiguo a propósito: el mensaje no confirma si la cuenta existe.
const description = computed(() =>
    sent.value
        ? t('Si :email está registrado, te enviamos un código de 6 dígitos. Caduca en 2 minutos.', {
              email: email ?? '',
          })
        : t('Te enviaremos un código a tu correo'),
);

// `autofocus` sólo actúa al cargar la página, no cuando el campo aparece después.
watch(otp, (field) => field?.focus());

provideKoreErrors(() => ({ ...request.errors, ...verification.errors }));

function send() {
    request.post('/magic-link', { onSuccess: () => (changing.value = false) });
}

function verify() {
    verification.post('/magic-link/verify', { onError: () => verification.reset() });
}

function change() {
    verification.reset();
    verification.clearErrors();
    changing.value = true;
}
</script>

<template>
    <AuthCard plain :title="t('Iniciar sesión con código')" :description="description">
        <form v-if="sent" class="space-y-4" @submit.prevent="verify">
            <KoreInputOtp
                ref="otp"
                v-model="verification.code"
                name="code"
                :aria-label="t('Código')"
                numeric
                required
            />

            <KoreButton type="submit" block :loading="verification.processing" :label="t('Verificar y entrar')" />

            <button
                type="button"
                class="block w-full cursor-pointer text-center text-sm text-kore-muted-fg hover:underline"
                @click="change"
            >
                {{ t('Cambiar correo') }}
            </button>
        </form>
        <form v-else class="space-y-4" @submit.prevent="send">
            <KoreInput
                v-model="request.email"
                name="email"
                type="email"
                :label="t('Correo electrónico')"
                autocomplete="username"
                required
                autofocus
            />

            <KoreButton type="submit" block :loading="request.processing" :label="t('Enviar código')" />
        </form>

        <template #footer>
            <Link href="/login" class="font-medium text-kore-primary-text hover:underline">
                {{ t('Volver al login normal') }}
            </Link>
        </template>
    </AuthCard>
</template>
