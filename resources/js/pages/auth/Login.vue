<script setup lang="ts">
import { Form, Link } from '@inertiajs/vue3';
import Button from '@/components/Button.vue';
import CheckboxField from '@/components/CheckboxField.vue';
import PasskeyLogin from '@/components/PasskeyLogin.vue';
import PasswordField from '@/components/PasswordField.vue';
import TextField from '@/components/TextField.vue';
import AuthLayout from '@/layouts/AuthLayout.vue';
import { buttonClass } from '@/lib/button';
import { useT } from '@/lib/t';

const providers = { google: 'Google', github: 'GitHub' };

interface Props {
    magic_links: boolean;
    passkeys: boolean;
    social: (keyof typeof providers)[];
}

defineProps<Props>();

const t = useT();
</script>

<template>
    <AuthLayout :title="t('Iniciar sesión')">
        <Form
            v-slot="{ errors, processing }"
            action="/login"
            method="post"
            :reset-on-error="['password']"
            class="grid gap-4"
        >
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
                autocomplete="current-password"
                required
                :error="errors.password"
            />
            <div class="flex flex-wrap items-center justify-between gap-x-4 text-sm">
                <CheckboxField :label="t('Mantener la sesión iniciada')" name="remember" value="true" />
                <Link href="/forgot-password" class="text-muted underline">{{ t('¿Olvidaste tu contraseña?') }}</Link>
            </div>
            <Button type="submit" :disabled="processing">{{ t('Entrar') }}</Button>
        </Form>

        <PasskeyLogin v-if="passkeys" />

        <Link v-if="magic_links" href="/magic-link" :class="buttonClass('secondary')">
            {{ t('Entrar con un código por correo') }}
        </Link>

        <a
            v-for="provider in social"
            :key="provider"
            :href="`/auth/${provider}/redirect`"
            :class="buttonClass('secondary')"
        >
            {{ t('Entrar con :provider', { provider: providers[provider] }) }}
        </a>

        <template #footer>
            {{ t('¿No tienes cuenta?') }}
            <Link href="/register" class="underline">{{ t('Crear cuenta') }}</Link>
        </template>
    </AuthLayout>
</template>
