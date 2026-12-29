<script setup lang="ts">
import { Form, Link } from '@inertiajs/vue3';
import Button from '@/components/Button.vue';
import AuthLayout from '@/layouts/AuthLayout.vue';
import { useT } from '@/lib/t';

defineProps<{ email: string }>();

const t = useT();
</script>

<template>
    <AuthLayout
        :title="t('Verifica tu correo')"
        :description="t('Enviamos un enlace a :email. Ábrelo para continuar.', { email })"
    >
        <Form v-slot="{ processing }" action="/email/verification-notification" method="post">
            <Button type="submit" :disabled="processing">{{ t('Reenviar el enlace') }}</Button>
        </Form>

        <template #footer>
            <Link href="/logout" method="post" as="button" class="cursor-pointer underline">
                {{ t('Cerrar sesión') }}
            </Link>
        </template>
    </AuthLayout>
</template>
