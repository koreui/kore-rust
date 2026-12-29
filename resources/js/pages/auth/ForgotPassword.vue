<script setup lang="ts">
import { Link, useForm } from '@inertiajs/vue3';
import { KoreInput, provideKoreErrors } from '@kore-ui/vue';
import { Mail } from '@lucide/vue';
import AuthCard from '@/components/AuthCard.vue';
import AuthSubmit from '@/components/AuthSubmit.vue';
import AuthLayout from '@/layouts/AuthLayout.vue';
import { useT } from '@/lib/t';

defineOptions({ layout: AuthLayout });

const t = useT();
const form = useForm({ email: '' });

provideKoreErrors(() => form.errors);
</script>

<template>
    <AuthCard
        :title="t('Recuperar contraseña')"
        :description="t('Te enviaremos un enlace para restablecerla.')"
        status-type="success"
    >
        <form class="space-y-4" @submit.prevent="form.post('/forgot-password')">
            <KoreInput
                v-model="form.email"
                name="email"
                type="email"
                :label="t('Correo electrónico')"
                placeholder="tu@email.com"
                :icon="Mail"
                autocomplete="username"
                required
                autofocus
            />

            <AuthSubmit :processing="form.processing">{{ t('Enviar enlace') }}</AuthSubmit>
        </form>

        <template #footer>
            <Link href="/login" class="font-medium text-kore-muted-fg hover:text-kore-fg">
                <span aria-hidden="true">←</span> {{ t('Volver al login') }}
            </Link>
        </template>
    </AuthCard>
</template>
