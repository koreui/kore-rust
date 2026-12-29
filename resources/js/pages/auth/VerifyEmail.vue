<script setup lang="ts">
import { Link, useForm } from '@inertiajs/vue3';
import { KoreButton } from '@kore-ui/vue';
import AuthCard from '@/components/AuthCard.vue';
import AuthLayout from '@/layouts/AuthLayout.vue';
import { useT } from '@/lib/t';

defineOptions({ layout: AuthLayout });

defineProps<{ email: string }>();

const t = useT();
const form = useForm({});
</script>

<template>
    <AuthCard
        plain
        :title="t('Verificar correo')"
        :heading="t('Verifica tu correo')"
        :description="t('Enviamos a :email un enlace de verificación. Revisa tu bandeja para continuar.', { email })"
    >
        <div class="flex flex-col gap-2">
            <form @submit.prevent="form.post('/email/verification-notification')">
                <KoreButton
                    type="submit"
                    block
                    :loading="form.processing"
                    :label="t('Reenviar email de verificación')"
                />
            </form>

            <Link
                href="/logout"
                method="post"
                as="button"
                class="cursor-pointer self-start text-sm text-kore-muted-fg hover:underline"
            >
                {{ t('Cerrar sesión') }}
            </Link>
        </div>
    </AuthCard>
</template>
