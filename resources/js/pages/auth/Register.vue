<script setup lang="ts">
import { Form, Link } from '@inertiajs/vue3';
import Button from '@/components/Button.vue';
import PasswordField from '@/components/PasswordField.vue';
import TextField from '@/components/TextField.vue';
import AuthLayout from '@/layouts/AuthLayout.vue';
import { useT } from '@/lib/t';

defineProps<{ invitations: boolean }>();

const t = useT();
</script>

<template>
    <AuthLayout :title="t('Crear cuenta')">
        <Form
            v-slot="{ errors, processing }"
            action="/register"
            method="post"
            :reset-on-error="['password', 'password_confirmation']"
            class="grid gap-4"
        >
            <TextField :label="t('Nombre completo')" name="name" autocomplete="name" required :error="errors.name" />
            <TextField
                :label="t('Correo electrónico')"
                name="email"
                type="email"
                autocomplete="username"
                required
                :error="errors.email"
            />
            <PasswordField
                :label="t('Contraseña')"
                name="password"
                autocomplete="new-password"
                required
                :hint="t('Al menos 10 caracteres, con letras y números.')"
                :error="errors.password"
            />
            <PasswordField
                :label="t('Confirmar contraseña')"
                name="password_confirmation"
                autocomplete="new-password"
                required
            />
            <TextField
                v-if="invitations"
                :label="t('Código de invitación')"
                name="invitation_code"
                autocomplete="off"
                autocapitalize="characters"
                required
                :hint="t('Te lo dio quien te invitó.')"
                :error="errors.invitation_code"
            />
            <Button type="submit" :disabled="processing">{{ t('Crear cuenta') }}</Button>
        </Form>

        <template #footer>
            {{ t('¿Ya tienes cuenta?') }}
            <Link href="/login" class="underline">{{ t('Inicia sesión') }}</Link>
        </template>
    </AuthLayout>
</template>
