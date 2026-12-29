<script setup lang="ts">
import { Link } from '@inertiajs/vue3';
import { KoreResult } from '@kore-ui/vue';
import { Clock } from '@lucide/vue';
import AuthCard from '@/components/AuthCard.vue';
import AuthLayout from '@/layouts/AuthLayout.vue';
import { useT } from '@/lib/t';

defineOptions({ layout: AuthLayout });

const t = useT();
</script>

<template>
    <AuthCard
        :title="t('Cuenta en revisión')"
        :heading="t('Tu cuenta está en revisión')"
        :description="t('Te avisaremos en cuanto quede activada.')"
    >
        <KoreResult
            status="info"
            title-as="h2"
            :icon="Clock"
            :title="t('Estamos revisando tu alta')"
            :description="
                t(
                    'Un administrador tiene que activar tu cuenta antes de que puedas usar la aplicación. No hace falta que hagas nada más.',
                )
            "
        />

        <template #footer>
            <Link
                href="/logout"
                method="post"
                as="button"
                class="cursor-pointer font-medium text-kore-primary-text hover:underline"
            >
                {{ t('Cerrar sesión') }}
            </Link>
        </template>
    </AuthCard>
</template>
