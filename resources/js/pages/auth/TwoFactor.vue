<script setup lang="ts">
import { router, useForm } from '@inertiajs/vue3';
import { KoreBadge, KoreButton, KoreClipboard, KoreInputOtp, provideKoreErrors, useConfirm } from '@kore-ui/vue';
import { visitAsync } from '@kore-ui/vue/inertia';
import { Check, Copy, RefreshCw, ShieldCheck, ShieldOff } from '@lucide/vue';
import PageHeader from '@/components/PageHeader.vue';
import AppLayout from '@/layouts/AppLayout.vue';
import { useT } from '@/lib/t';

defineOptions({ layout: AppLayout });

const url = '/user/two-factor-authentication';

interface Props {
    /** La activación a medias: falta confirmar el primer código. */
    setup: { qr_code: string; secret: string } | null;
    /** `null` si no está activada; vacía si ya se usaron todos. */
    recovery_codes: string[] | null;
}

defineProps<Props>();

const t = useT();
const confirm = useConfirm();
const form = useForm({ code: '' });

provideKoreErrors(() => form.errors);

const enable = () => visitAsync((visit) => router.post(url, {}, visit));
const cancel = () => visitAsync((visit) => router.delete(url, visit));
const regenerate = () =>
    visitAsync((visit) => router.post('/user/two-factor-recovery-codes', {}, { preserveScroll: true, ...visit }));

function submit() {
    form.post('/user/confirmed-two-factor-authentication', { onFinish: () => form.reset() });
}

function disable() {
    return confirm({
        title: t('¿Desactivar la verificación en dos pasos?'),
        description: t('Tu contraseña bastará para entrar en tu cuenta.'),
        type: 'destructive',
        confirmText: t('Desactivar'),
        onConfirm: cancel,
    });
}
</script>

<template>
    <PageHeader :title="t('Verificación en dos pasos')" />

    <div class="rounded-2xl border border-kore-border bg-kore-surface p-6">
        <template v-if="recovery_codes">
            <div class="flex items-center gap-2">
                <h2 class="text-lg font-semibold tracking-tight">{{ t('Códigos de recuperación') }}</h2>
                <KoreBadge size="sm" color="success" :icon="Check" :label="t('Activada')" />
            </div>
            <p class="mt-1 text-sm text-kore-muted-fg">
                {{ t('Guarda estos códigos de recuperación: cada uno sirve una vez si pierdes el teléfono.') }}
            </p>

            <ul
                v-if="recovery_codes.length > 0"
                class="mt-4 grid max-w-xl gap-x-6 gap-y-1 rounded-xl border border-kore-border bg-kore-bg px-4 py-3 font-mono text-sm sm:grid-cols-2"
            >
                <li v-for="code in recovery_codes" :key="code">{{ code }}</li>
            </ul>
            <p v-else class="mt-4 text-sm">{{ t('Ya usaste todos los códigos. Genera otros.') }}</p>

            <div class="mt-4 flex flex-wrap gap-3">
                <KoreClipboard
                    v-if="recovery_codes.length > 0"
                    v-slot="{ copy, copied }"
                    :text="recovery_codes.join('\n')"
                >
                    <KoreButton
                        variant="outline"
                        :icon="copied ? Check : Copy"
                        :label="copied ? t('Copiado') : t('Copiar')"
                        @click="copy"
                    />
                </KoreClipboard>
                <KoreButton
                    variant="outline"
                    :icon="RefreshCw"
                    :label="t('Generar otros códigos')"
                    :action="regenerate"
                />
                <KoreButton
                    variant="outline"
                    color="destructive"
                    :icon="ShieldOff"
                    :label="t('Desactivar')"
                    @click="disable"
                />
            </div>
        </template>

        <template v-else-if="setup">
            <h2 class="text-lg font-semibold tracking-tight">{{ t('Escanea el código') }}</h2>
            <p class="mt-1 text-sm text-kore-muted-fg">
                {{ t('Hazlo con tu aplicación de autenticación y escribe el código que te muestre.') }}
            </p>

            <div class="mt-4 flex flex-col gap-6 sm:flex-row">
                <img
                    :src="`data:image/svg+xml,${encodeURIComponent(setup.qr_code)}`"
                    :alt="t('Código QR para la aplicación de autenticación')"
                    class="size-48 shrink-0 rounded-xl border border-kore-border"
                />
                <div class="min-w-0 space-y-4">
                    <div class="text-sm">
                        <p class="text-kore-muted-fg">{{ t('Si no puedes escanearlo, escribe esta clave:') }}</p>
                        <div class="mt-1 flex items-center gap-2">
                            <code class="font-mono break-all">{{ setup.secret }}</code>
                            <KoreClipboard variant="icon" size="sm" :text="setup.secret" :label="t('Clave')" />
                        </div>
                    </div>

                    <form class="space-y-4" @submit.prevent="submit">
                        <KoreInputOtp v-model="form.code" name="code" :label="t('Código')" numeric required />
                        <div class="flex flex-wrap gap-3">
                            <KoreButton
                                type="submit"
                                :icon="Check"
                                :loading="form.processing"
                                :label="t('Confirmar')"
                            />
                            <KoreButton variant="outline" :label="t('Cancelar')" :action="cancel" />
                        </div>
                    </form>
                </div>
            </div>
        </template>

        <template v-else>
            <div class="flex items-center gap-2">
                <h2 class="text-lg font-semibold tracking-tight">{{ t('Aplicación de autenticación') }}</h2>
                <KoreBadge size="sm" color="secondary" :label="t('Desactivada')" />
            </div>
            <p class="mt-1 text-sm text-kore-muted-fg">
                {{ t('Al entrar te pediremos también un código de tu aplicación de autenticación.') }}
            </p>

            <KoreButton class="mt-4" :icon="ShieldCheck" :label="t('Activar')" :action="enable" />
        </template>
    </div>
</template>
