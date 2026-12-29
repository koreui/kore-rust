<script setup lang="ts">
import { Form } from '@inertiajs/vue3';
import Button from '@/components/Button.vue';
import PasswordField from '@/components/PasswordField.vue';
import TextField from '@/components/TextField.vue';
import AuthLayout from '@/layouts/AuthLayout.vue';
import { useT } from '@/lib/t';

defineProps<{ token: string; email: string }>();

const t = useT();
</script>

<template>
    <AuthLayout :title="t('Restablecer contraseña')">
        <Form
            v-slot="{ errors, processing }"
            action="/reset-password"
            method="post"
            :reset-on-error="['password', 'password_confirmation']"
            class="grid gap-4"
        >
            <input type="hidden" name="token" :value="token" />
            <TextField
                :label="t('Correo electrónico')"
                name="email"
                type="email"
                autocomplete="username"
                :default-value="email"
                readonly
                :error="errors.email"
            />
            <PasswordField
                :label="t('Nueva contraseña')"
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
            <Button type="submit" :disabled="processing">{{ t('Restablecer contraseña') }}</Button>
        </Form>
    </AuthLayout>
</template>
