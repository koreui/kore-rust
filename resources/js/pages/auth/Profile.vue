<script setup lang="ts">
import { useForm, usePage } from '@inertiajs/vue3';
import { KoreButton, KoreInput, KorePassword, provideKoreErrors } from '@kore-ui/vue';
import { Check, Mail, User } from '@lucide/vue';
import PageHeader from '@/components/PageHeader.vue';
import AppLayout from '@/layouts/AppLayout.vue';
import { useT } from '@/lib/t';

defineOptions({ layout: AppLayout });

const page = usePage();
const t = useT();
const profile = useForm({ name: page.props.auth?.name ?? '', email: page.props.auth?.email ?? '' });
const password = useForm({ current_password: '', password: '', password_confirmation: '' });

provideKoreErrors(() => ({ ...profile.errors, ...password.errors }));

function changePassword() {
    password.put('/user/password', { preserveScroll: true, onFinish: () => password.reset() });
}
</script>

<template>
    <PageHeader :title="t('Mi perfil')" />

    <div class="rounded-2xl border border-kore-border bg-kore-surface p-6">
        <h2 class="text-lg font-semibold tracking-tight">{{ t('Datos de la cuenta') }}</h2>
        <p class="mt-1 text-sm text-kore-muted-fg">
            {{ t('Si cambias el correo, tendrás que verificarlo otra vez.') }}
        </p>

        <form
            class="mt-4 max-w-xl space-y-4"
            @submit.prevent="profile.put('/user/profile-information', { preserveScroll: true })"
        >
            <KoreInput
                v-model="profile.name"
                name="name"
                :label="t('Nombre completo')"
                :icon="User"
                autocomplete="name"
                required
            />
            <KoreInput
                v-model="profile.email"
                name="email"
                type="email"
                :label="t('Correo electrónico')"
                :icon="Mail"
                autocomplete="email"
                required
            />

            <KoreButton type="submit" :icon="Check" :loading="profile.processing" :label="t('Guardar')" />
        </form>
    </div>

    <div class="mt-6 rounded-2xl border border-kore-border bg-kore-surface p-6">
        <h2 class="text-lg font-semibold tracking-tight">{{ t('Contraseña') }}</h2>
        <p class="mt-1 text-sm text-kore-muted-fg">
            {{ t('Cambiarla cierra tus otras sesiones y retira tus tokens de la API.') }}
        </p>

        <form class="mt-4 max-w-xl space-y-4" @submit.prevent="changePassword">
            <KorePassword
                v-model="password.current_password"
                name="current_password"
                :label="t('Contraseña actual')"
                required
            />
            <KorePassword
                v-model="password.password"
                name="password"
                :label="t('Nueva contraseña')"
                :hint="t('Al menos 10 caracteres, con letras y números.')"
                autocomplete="new-password"
                required
            />
            <KorePassword
                v-model="password.password_confirmation"
                name="password_confirmation"
                :label="t('Confirmar contraseña')"
                autocomplete="new-password"
                required
            />

            <KoreButton type="submit" :loading="password.processing" :label="t('Cambiar contraseña')" />
        </form>
    </div>
</template>
