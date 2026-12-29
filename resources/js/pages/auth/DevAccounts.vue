<script setup lang="ts">
import { router } from '@inertiajs/vue3';
import Alert from '@/components/Alert.vue';
import Badge from '@/components/Badge.vue';
import Button from '@/components/Button.vue';
import Card from '@/components/Card.vue';
import EmptyState from '@/components/EmptyState.vue';
import AppLayout from '@/layouts/AppLayout.vue';
import { useT } from '@/lib/t';

interface Account {
    id: number;
    name: string;
    email: string;
    is_current: boolean;
}

defineProps<{ accounts: Record<string, Account[]> }>();

const t = useT();
</script>

<template>
    <AppLayout :title="t('Cambiar de cuenta')">
        <Alert type="warning" :title="t('Atajo de desarrollo')">
            {{ t('Esta pantalla sólo existe con APP_ENV=local. Entrar cambia tu sesión por la de la cuenta elegida.') }}
        </Alert>

        <EmptyState v-if="Object.keys(accounts).length === 0" :title="t('No hay cuentas de demostración')">
            {{ t('Créalas con `laravel db:seed`.') }}
        </EmptyState>

        <Card v-for="(items, role) in accounts" :key="role" :title="t(role)">
            <ul class="divide-y divide-line">
                <li
                    v-for="{ id, name, email, is_current } in items"
                    :key="id"
                    class="flex flex-wrap items-center justify-between gap-3 py-3"
                >
                    <div class="min-w-0">
                        <p class="truncate font-medium">{{ name }}</p>
                        <p class="truncate text-sm text-muted">{{ email }}</p>
                    </div>
                    <Badge v-if="is_current" color="success">{{ t('Sesión actual') }}</Badge>
                    <Button
                        v-else
                        variant="secondary"
                        :aria-label="t('Entrar como :name', { name })"
                        @click="router.post(`/dev/switch-account/${id}`)"
                    >
                        {{ t('Entrar') }}
                    </Button>
                </li>
            </ul>
        </Card>
    </AppLayout>
</template>
