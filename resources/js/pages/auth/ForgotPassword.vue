<script setup lang="ts">
import { Form, Link } from '@inertiajs/vue3';
import Button from '@/components/Button.vue';
import TextField from '@/components/TextField.vue';
import AuthLayout from '@/layouts/AuthLayout.vue';
import { useT } from '@/lib/t';

const t = useT();
</script>

<template>
    <AuthLayout :title="t('Recuperar contraseña')" :description="t('Te enviaremos un enlace para elegir una nueva.')">
        <Form v-slot="{ errors, processing }" action="/forgot-password" method="post" class="grid gap-4">
            <TextField
                :label="t('Correo electrónico')"
                name="email"
                type="email"
                autocomplete="username"
                required
                :error="errors.email"
            />
            <Button type="submit" :disabled="processing">{{ t('Enviar enlace') }}</Button>
        </Form>

        <template #footer>
            <Link href="/login" class="underline">{{ t('Volver al inicio de sesión') }}</Link>
        </template>
    </AuthLayout>
</template>
