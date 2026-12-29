<script setup lang="ts">
import { Link, useForm } from '@inertiajs/vue3';
import { KoreInput, KorePassword, provideKoreErrors } from '@kore-ui/vue';
import { Mail, Ticket, User } from '@lucide/vue';
import AuthCard from '@/components/AuthCard.vue';
import AuthSubmit from '@/components/AuthSubmit.vue';
import AuthLayout from '@/layouts/AuthLayout.vue';
import { useT } from '@/lib/t';

defineOptions({ layout: AuthLayout });

const { invitations } = defineProps<{ invitations: boolean }>();

const t = useT();
const form = useForm({ name: '', email: '', password: '', password_confirmation: '', invitation_code: '' });

provideKoreErrors(() => form.errors);

function submit() {
    form.transform(({ invitation_code, ...data }) => (invitations ? { ...data, invitation_code } : data)).post(
        '/register',
        { onError: () => form.reset('password', 'password_confirmation') },
    );
}
</script>

<template>
    <AuthCard
        :title="t('Crear cuenta')"
        :heading="t('Crear tu cuenta')"
        :description="t('Empieza en menos de un minuto.')"
    >
        <form class="space-y-4" @submit.prevent="submit">
            <KoreInput
                v-model="form.name"
                name="name"
                :label="t('Nombre completo')"
                placeholder="Ada Lovelace"
                :icon="User"
                autocomplete="name"
                required
                autofocus
            />
            <KoreInput
                v-model="form.email"
                name="email"
                type="email"
                :label="t('Correo electrónico')"
                placeholder="tu@email.com"
                :icon="Mail"
                autocomplete="username"
                required
            />
            <KorePassword
                v-model="form.password"
                name="password"
                :label="t('Contraseña')"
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
            <KoreInput
                v-if="invitations"
                v-model="form.invitation_code"
                name="invitation_code"
                :label="t('Código de invitación')"
                placeholder="ABCD1234"
                :icon="Ticket"
                :hint="t('Te lo dio quien te invitó.')"
                autocomplete="off"
                autocapitalize="characters"
                required
            />

            <AuthSubmit :processing="form.processing" arrow>{{ t('Crear cuenta') }}</AuthSubmit>
        </form>

        <template #footer>
            {{ t('¿Ya tienes cuenta?') }}
            <Link href="/login" class="font-medium text-kore-primary-text hover:underline">
                {{ t('Inicia sesión') }}
            </Link>
        </template>
    </AuthCard>
</template>
