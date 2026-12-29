<script setup lang="ts">
import { useForm } from '@inertiajs/vue3';
import { KoreButton, KorePassword, provideKoreErrors } from '@kore-ui/vue';
import AuthCard from '@/components/AuthCard.vue';
import AuthLayout from '@/layouts/AuthLayout.vue';
import { useT } from '@/lib/t';

defineOptions({ layout: AuthLayout });

const t = useT();
const form = useForm({ password: '' });

provideKoreErrors(() => form.errors);

function submit() {
    form.post('/user/confirm-password', { onError: () => form.reset() });
}
</script>

<template>
    <AuthCard
        plain
        :title="t('Confirmar contraseña')"
        :heading="t('Confirma tu contraseña')"
        :description="t('Confirma tu contraseña para continuar.')"
    >
        <form class="space-y-4" @submit.prevent="submit">
            <KorePassword v-model="form.password" name="password" :label="t('Contraseña')" required autofocus />

            <KoreButton type="submit" block :loading="form.processing" :label="t('Confirmar')" />
        </form>
    </AuthCard>
</template>
