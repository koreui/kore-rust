<script setup lang="ts">
import { useForm } from '@inertiajs/vue3';
import { KoreButton, KoreInput, KorePassword, provideKoreErrors } from '@kore-ui/vue';
import AuthCard from '@/components/AuthCard.vue';
import AuthLayout from '@/layouts/AuthLayout.vue';
import { useT } from '@/lib/t';

defineOptions({ layout: AuthLayout });

const { token, email } = defineProps<{ token: string; email: string }>();

const t = useT();
const form = useForm({ token, email, password: '', password_confirmation: '' });

provideKoreErrors(() => form.errors);

function submit() {
    form.post('/reset-password', { onError: () => form.reset('password', 'password_confirmation') });
}
</script>

<template>
    <AuthCard plain :title="t('Restablecer contraseña')">
        <form class="space-y-4" @submit.prevent="submit">
            <KoreInput
                v-model="form.email"
                name="email"
                type="email"
                :label="t('Correo electrónico')"
                autocomplete="username"
                readonly
                required
            />
            <KorePassword
                v-model="form.password"
                name="password"
                :label="t('Nueva contraseña')"
                :hint="t('Al menos 10 caracteres, con letras y números.')"
                autocomplete="new-password"
                required
            />
            <KorePassword
                v-model="form.password_confirmation"
                name="password_confirmation"
                :label="t('Confirmar contraseña')"
                autocomplete="new-password"
                required
            />

            <KoreButton type="submit" block :loading="form.processing" :label="t('Restablecer contraseña')" />
        </form>
    </AuthCard>
</template>
