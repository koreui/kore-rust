<script setup lang="ts">
import { router } from '@inertiajs/vue3';
import { computed } from 'vue';
import Badge from '@/components/Badge.vue';
import Button from '@/components/Button.vue';
import Card from '@/components/Card.vue';
import { useT } from '@/lib/t';
import type { AccountState } from '@/types';

const colors = { pending: 'warning', active: 'success', suspended: 'danger' } as const;

const { userId, status } = defineProps<{ userId: number; status: AccountState }>();

const t = useT();
const next = computed(() => (status.value === 'active' ? 'suspended' : 'active'));

function change() {
    router.put(`/users/${userId}/status`, { status: next.value }, { preserveScroll: true });
}
</script>

<template>
    <Card :title="t('Estado de la cuenta')" :description="t('Quien no está activo no puede usar la aplicación.')">
        <template #actions>
            <Badge :color="colors[status.value]">{{ t(status.label) }}</Badge>
        </template>

        <Button v-if="status.can_change" :variant="next === 'active' ? 'primary' : 'danger'" @click="change">
            {{ next === 'active' ? t('Activar cuenta') : t('Suspender cuenta') }}
        </Button>
        <p v-else class="text-sm text-muted">{{ t('No puedes cambiar el estado de tu propia cuenta.') }}</p>
    </Card>
</template>
