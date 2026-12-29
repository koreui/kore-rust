<script setup lang="ts">
import { Link, usePage } from '@inertiajs/vue3';
import { Layers, ShieldCheck, Users } from '@lucide/vue';
import Card from '@/components/Card.vue';
import AppLayout from '@/layouts/AppLayout.vue';
import { useT } from '@/lib/t';
import { useCan } from '@/lib/use-can';

const icons = { users: Users, permissions: ShieldCheck, modules: Layers };

interface Stat {
    icon: keyof typeof icons;
    label: string;
    value: number;
}

defineProps<{ stats: Stat[] }>();

const page = usePage();
const t = useT();
const can = useCan();
</script>

<template>
    <AppLayout :title="t('Dashboard')">
        <p class="text-lg">{{ t('Hola, :name', { name: page.props.auth?.name ?? '' }) }}</p>

        <dl class="grid gap-4 md:grid-cols-3">
            <div
                v-for="{ icon, label, value } in stats"
                :key="icon"
                class="grid gap-2 rounded-lg border border-line bg-surface p-5"
            >
                <dt class="flex items-center justify-between text-sm text-muted">
                    {{ label }}
                    <component :is="icons[icon]" aria-hidden="true" class="size-4" />
                </dt>
                <dd class="text-3xl font-semibold tabular-nums">{{ value }}</dd>
            </div>
        </dl>

        <Card
            v-if="can('users.view')"
            :title="t('Gestionar usuarios')"
            :description="t('Crear, editar y asignar roles a los usuarios del sistema.')"
        >
            <Link href="/users" class="justify-self-start text-sm text-accent underline">{{ t('Ver usuarios') }}</Link>
        </Card>

        <Card
            v-if="page.props.toggles.passkeys"
            :title="t('Passkeys')"
            :description="t('Entra con la huella, la cara o el PIN del dispositivo, sin contraseña.')"
        >
            <Link href="/user/passkeys" class="justify-self-start text-sm text-accent underline">
                {{ t('Gestionar passkeys') }}
            </Link>
        </Card>

        <Card
            v-if="page.props.toggles.docs"
            :title="t('Documentación')"
            :description="t('Arquitectura, patrón CRUD, autorización y deployment.')"
        >
            <Link href="/docs" class="justify-self-start text-sm text-accent underline">
                {{ t('Ver documentación') }}
            </Link>
        </Card>
    </AppLayout>
</template>
