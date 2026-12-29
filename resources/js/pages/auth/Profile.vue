<script setup lang="ts">
import { Form } from '@inertiajs/vue3';
import Button from '@/components/Button.vue';
import Card from '@/components/Card.vue';
import PasswordField from '@/components/PasswordField.vue';
import TextField from '@/components/TextField.vue';
import AppLayout from '@/layouts/AppLayout.vue';
import { useT } from '@/lib/t';

defineProps<{ name: string; email: string }>();

const t = useT();
</script>

<template>
    <AppLayout :title="t('Mi perfil')">
        <div class="grid max-w-xl gap-6">
            <Card
                :title="t('Datos de la cuenta')"
                :description="t('Si cambias el correo, tendrás que verificarlo otra vez.')"
            >
                <Form
                    v-slot="{ errors, processing }"
                    action="/user/profile-information"
                    method="put"
                    :options="{ preserveScroll: true }"
                    class="grid gap-4"
                >
                    <TextField
                        :label="t('Nombre completo')"
                        name="name"
                        autocomplete="name"
                        :default-value="name"
                        required
                        :error="errors.name"
                    />
                    <TextField
                        :label="t('Correo electrónico')"
                        name="email"
                        type="email"
                        autocomplete="email"
                        :default-value="email"
                        required
                        :error="errors.email"
                    />
                    <div>
                        <Button type="submit" :disabled="processing">{{ t('Guardar') }}</Button>
                    </div>
                </Form>
            </Card>

            <Card
                :title="t('Contraseña')"
                :description="t('Cambiarla cierra tus otras sesiones y retira tus tokens de la API.')"
            >
                <Form
                    v-slot="{ errors, processing }"
                    action="/user/password"
                    method="put"
                    :options="{ preserveScroll: true }"
                    reset-on-success
                    reset-on-error
                    class="grid gap-4"
                >
                    <PasswordField
                        :label="t('Contraseña actual')"
                        name="current_password"
                        autocomplete="current-password"
                        required
                        :error="errors.current_password"
                    />
                    <PasswordField
                        :label="t('Nueva contraseña')"
                        name="password"
                        autocomplete="new-password"
                        required
                        :hint="t('Al menos 10 caracteres, con letras y números.')"
                        :error="errors.password"
                    />
                    <PasswordField
                        :label="t('Confirmar contraseña')"
                        name="password_confirmation"
                        autocomplete="new-password"
                        required
                    />
                    <div>
                        <Button type="submit" :disabled="processing">{{ t('Cambiar contraseña') }}</Button>
                    </div>
                </Form>
            </Card>
        </div>
    </AppLayout>
</template>
