<script setup lang="ts">
import { Form } from '@inertiajs/vue3';
import Button from '@/components/Button.vue';
import PasswordField from '@/components/PasswordField.vue';
import AuthLayout from '@/layouts/AuthLayout.vue';
import { useT } from '@/lib/t';

const t = useT();
</script>

<template>
    <AuthLayout :title="t('Confirmar contraseña')" :description="t('Confirma tu contraseña para continuar.')">
        <Form
            v-slot="{ errors, processing }"
            action="/user/confirm-password"
            method="post"
            reset-on-error
            class="grid gap-4"
        >
            <PasswordField
                :label="t('Contraseña')"
                name="password"
                autocomplete="current-password"
                autofocus
                required
                :error="errors.password"
            />
            <Button type="submit" :disabled="processing">{{ t('Confirmar') }}</Button>
        </Form>
    </AuthLayout>
</template>
