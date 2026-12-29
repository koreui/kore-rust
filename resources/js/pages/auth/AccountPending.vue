<script setup lang="ts">
import { Link } from '@inertiajs/vue3';
import Alert from '@/components/Alert.vue';
import AuthLayout from '@/layouts/AuthLayout.vue';
import { useT } from '@/lib/t';

const t = useT();
</script>

<template>
    <AuthLayout :title="t('Tu cuenta está en revisión')" :description="t('Te avisaremos en cuanto quede activada.')">
        <Alert :title="t('Estamos revisando tu alta')">
            {{
                t(
                    'Un administrador tiene que activar tu cuenta antes de que puedas usar la aplicación. No hace falta que hagas nada más.',
                )
            }}
        </Alert>

        <template #footer>
            <Link href="/logout" method="post" as="button" class="cursor-pointer underline">
                {{ t('Cerrar sesión') }}
            </Link>
        </template>
    </AuthLayout>
</template>
