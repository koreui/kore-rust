<script setup lang="ts">
import { Form, Link } from '@inertiajs/vue3';
import { computed, ref } from 'vue';
import Button from '@/components/Button.vue';
import TextField from '@/components/TextField.vue';
import AuthLayout from '@/layouts/AuthLayout.vue';
import { useT } from '@/lib/t';

/** `email` llega cuando ya se pidió un código en esta sesión. */
const { email } = defineProps<{ email: string | null }>();

const t = useT();
const changing = ref(false);
const sent = computed(() => email !== null && !changing.value);
const description = computed(() =>
    sent.value
        ? t('Si :email tiene una cuenta, le enviamos un código de 6 dígitos. Caduca en 2 minutos.', {
              email: email ?? '',
          })
        : t('Te enviaremos un código a tu correo.'),
);
</script>

<template>
    <AuthLayout :title="t('Entrar con un código')" :description="description">
        <Form
            v-if="sent"
            v-slot="{ errors, processing }"
            action="/magic-link/verify"
            method="post"
            reset-on-error
            class="grid gap-4"
        >
            <TextField
                :label="t('Código')"
                name="code"
                inputmode="numeric"
                autocomplete="one-time-code"
                :maxlength="6"
                autofocus
                required
                :error="errors.code"
            />
            <Button type="submit" :disabled="processing">{{ t('Verificar y entrar') }}</Button>
            <Button variant="secondary" @click="changing = true">
                {{ t('Pedir otro código o cambiar el correo') }}
            </Button>
        </Form>
        <Form
            v-else
            v-slot="{ errors, processing }"
            action="/magic-link"
            method="post"
            class="grid gap-4"
            @success="changing = false"
        >
            <TextField
                :label="t('Correo electrónico')"
                name="email"
                type="email"
                autocomplete="username"
                :default-value="email ?? ''"
                required
                :error="errors.email"
            />
            <Button type="submit" :disabled="processing">{{ t('Enviar código') }}</Button>
        </Form>

        <template #footer>
            <Link href="/login" class="underline">{{ t('Volver al inicio de sesión') }}</Link>
        </template>
    </AuthLayout>
</template>
