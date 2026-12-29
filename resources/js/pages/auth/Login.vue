<script setup lang="ts">
import { Link, useForm } from '@inertiajs/vue3';
import { KoreCheckbox, KoreInput, KorePassword, provideKoreErrors } from '@kore-ui/vue';
import { Mail } from '@lucide/vue';
import AuthCard from '@/components/AuthCard.vue';
import AuthOption from '@/components/AuthOption.vue';
import AuthSubmit from '@/components/AuthSubmit.vue';
import PasskeyLogin from '@/components/PasskeyLogin.vue';
import AuthLayout from '@/layouts/AuthLayout.vue';
import { useT } from '@/lib/t';

defineOptions({ layout: AuthLayout });

const providers = { google: 'Google', github: 'GitHub' };

interface Props {
    magic_links: boolean;
    passkeys: boolean;
    social: (keyof typeof providers)[];
}

defineProps<Props>();

const t = useT();
const form = useForm({ email: '', password: '', remember: false });

provideKoreErrors(() => form.errors);

function submit() {
    form.post('/login', { onError: () => form.reset('password') });
}
</script>

<template>
    <AuthCard
        :title="t('Iniciar sesión')"
        :heading="t('Bienvenido de vuelta')"
        :description="t('Accede a tu cuenta para continuar.')"
    >
        <form class="space-y-4" @submit.prevent="submit">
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

            <div class="relative">
                <KorePassword v-model="form.password" name="password" :label="t('Contraseña')" required />
                <Link
                    href="/forgot-password"
                    class="absolute top-0 right-0 text-xs font-medium text-kore-primary-text hover:underline"
                >
                    {{ t('¿Olvidaste tu contraseña?') }}
                </Link>
            </div>

            <KoreCheckbox v-model="form.remember" name="remember" :label="t('Mantener sesión iniciada')" />

            <AuthSubmit :processing="form.processing" arrow>{{ t('Entrar') }}</AuthSubmit>
        </form>

        <template v-if="passkeys || magic_links || social.length > 0">
            <div class="my-5 flex items-center gap-3 text-xs text-kore-muted-fg uppercase">
                <span class="flex-1 border-t border-kore-border" />
                {{ t('o continúa con') }}
                <span class="flex-1 border-t border-kore-border" />
            </div>

            <div class="space-y-2">
                <PasskeyLogin v-if="passkeys" />

                <AuthOption v-if="magic_links" :as="Link" href="/magic-link">
                    <Mail aria-hidden="true" class="size-4" />
                    {{ t('Código por email') }}
                </AuthOption>

                <div v-if="social.length > 0" class="grid gap-2" :class="{ 'sm:grid-cols-2': social.length > 1 }">
                    <AuthOption v-for="provider in social" :key="provider" as="a" :href="`/auth/${provider}/redirect`">
                        {{ providers[provider] }}
                    </AuthOption>
                </div>
            </div>
        </template>

        <template #footer>
            {{ t('¿No tienes cuenta?') }}
            <Link href="/register" class="font-medium text-kore-primary-text hover:underline">
                {{ t('Crear cuenta') }}
            </Link>
        </template>
    </AuthCard>
</template>
