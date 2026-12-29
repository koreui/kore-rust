<script setup lang="ts">
import { Form, router } from '@inertiajs/vue3';
import { ref } from 'vue';
import Button from '@/components/Button.vue';
import Card from '@/components/Card.vue';
import ConfirmDialog from '@/components/ConfirmDialog.vue';
import CopyButton from '@/components/CopyButton.vue';
import TextField from '@/components/TextField.vue';
import AppLayout from '@/layouts/AppLayout.vue';
import { useT } from '@/lib/t';

const url = '/user/two-factor-authentication';

interface Props {
    /** La activación a medias: falta confirmar el primer código. */
    setup: { qr_code: string; secret: string } | null;
    /** `null` si no está activada; vacía si ya se usaron todos. */
    recovery_codes: string[] | null;
}

defineProps<Props>();

const t = useT();
const disabling = ref(false);
</script>

<template>
    <AppLayout :title="t('Verificación en dos pasos')">
        <div class="max-w-xl">
            <Card
                v-if="recovery_codes"
                :title="t('Activada')"
                :description="t('Guarda estos códigos de recuperación: cada uno sirve una vez si pierdes el teléfono.')"
            >
                <ul v-if="recovery_codes.length > 0" class="grid gap-1 font-mono text-sm sm:grid-cols-2">
                    <li v-for="code in recovery_codes" :key="code">{{ code }}</li>
                </ul>
                <p v-else class="text-sm">{{ t('Ya usaste todos los códigos. Genera otros.') }}</p>
                <div class="flex flex-wrap gap-3">
                    <CopyButton v-if="recovery_codes.length > 0" :value="recovery_codes.join('\n')" />
                    <Button variant="secondary" @click="router.post('/user/two-factor-recovery-codes')">
                        {{ t('Generar otros códigos') }}
                    </Button>
                    <Button variant="danger" @click="disabling = true">{{ t('Desactivar') }}</Button>
                </div>
                <ConfirmDialog
                    :open="disabling"
                    :title="t('¿Desactivar la verificación en dos pasos?')"
                    :description="t('Tu contraseña bastará para entrar en tu cuenta.')"
                    :confirm-label="t('Desactivar')"
                    @confirm="router.delete(url)"
                    @close="disabling = false"
                />
            </Card>

            <Card
                v-else-if="setup"
                :title="t('Escanea el código')"
                :description="t('Hazlo con tu aplicación de autenticación y escribe el código que te muestre.')"
            >
                <img
                    :src="`data:image/svg+xml,${encodeURIComponent(setup.qr_code)}`"
                    :alt="t('Código QR para la aplicación de autenticación')"
                    class="size-48 rounded-md"
                />
                <div class="grid justify-items-start gap-2 text-sm">
                    <p class="text-muted">{{ t('Si no puedes escanearlo, escribe esta clave:') }}</p>
                    <code class="font-mono break-all">{{ setup.secret }}</code>
                    <CopyButton :value="setup.secret" />
                </div>
                <Form
                    v-slot="{ errors, processing }"
                    action="/user/confirmed-two-factor-authentication"
                    method="post"
                    reset-on-error
                    class="grid gap-4"
                >
                    <TextField
                        :label="t('Código')"
                        name="code"
                        inputmode="numeric"
                        autocomplete="one-time-code"
                        required
                        :error="errors.code"
                    />
                    <div class="flex flex-wrap gap-3">
                        <Button type="submit" :disabled="processing">{{ t('Confirmar') }}</Button>
                        <Button variant="secondary" @click="router.delete(url)">{{ t('Cancelar') }}</Button>
                    </div>
                </Form>
            </Card>

            <Card
                v-else
                :title="t('Desactivada')"
                :description="t('Al entrar te pediremos también un código de tu aplicación de autenticación.')"
            >
                <div>
                    <Button @click="router.post(url)">{{ t('Activar') }}</Button>
                </div>
            </Card>
        </div>
    </AppLayout>
</template>
