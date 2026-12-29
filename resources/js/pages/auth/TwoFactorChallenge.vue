<script setup lang="ts">
import { Form } from '@inertiajs/vue3';
import Button from '@/components/Button.vue';
import TextField from '@/components/TextField.vue';
import AuthLayout from '@/layouts/AuthLayout.vue';
import { useT } from '@/lib/t';

const t = useT();
</script>

<template>
    <AuthLayout
        :title="t('Verificación en dos pasos')"
        :description="t('Escribe el código de tu aplicación de autenticación o un código de recuperación.')"
    >
        <Form
            v-slot="{ errors, processing }"
            action="/two-factor-challenge"
            method="post"
            reset-on-error
            class="grid gap-4"
        >
            <TextField
                :label="t('Código')"
                name="code"
                autocomplete="one-time-code"
                autofocus
                required
                :error="errors.code"
            />
            <Button type="submit" :disabled="processing">{{ t('Continuar') }}</Button>
        </Form>
    </AuthLayout>
</template>
