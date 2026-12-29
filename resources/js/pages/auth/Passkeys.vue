<script setup lang="ts">
import { router } from '@inertiajs/vue3';
import { KoreAlert, KoreBadge, KoreButton, KoreEmptyState, KoreInput, useConfirm } from '@kore-ui/vue';
import { visitAsync } from '@kore-ui/vue/inertia';
import { Passkeys as Client, ServerError } from '@laravel/passkeys';
import { KeyRound, Trash2 } from '@lucide/vue';
import { onMounted, ref } from 'vue';
import PageHeader from '@/components/PageHeader.vue';
import AppLayout from '@/layouts/AppLayout.vue';
import { useDateTime } from '@/lib/dates';
import { usePasskeyError } from '@/lib/passkeys';
import { useT } from '@/lib/t';

defineOptions({ layout: AppLayout });

interface Passkey {
    id: number;
    name: string;
    authenticator: string | null;
    created_at: string;
    last_used_at: string | null;
}

defineProps<{ passkeys: Passkey[] }>();

const t = useT();
const dateTime = useDateTime();
const describe = usePasskeyError();
const confirm = useConfirm();
const name = ref('');
const busy = ref(false);
const supported = ref(true);
const error = ref<string | null>(null);

onMounted(() => (supported.value = Client.isSupported()));

async function register() {
    busy.value = true;
    error.value = null;

    try {
        await Client.register({ name: name.value });
        name.value = '';
        router.reload();
    } catch (reason) {
        // La confirmación de contraseña caducó con la pantalla abierta: recargar la vuelve a pedir.
        if (reason instanceof ServerError && reason.status === 423) {
            router.visit('/user/passkeys');
        } else {
            error.value = describe(reason);
        }
    } finally {
        busy.value = false;
    }
}

function remove(passkey: Passkey) {
    return confirm({
        title: t('¿Eliminar la passkey «:name»?', { name: passkey.name }),
        description: t('El dispositivo dejará de servir para entrar.'),
        type: 'destructive',
        confirmText: t('Eliminar'),
        onConfirm: () =>
            visitAsync((visit) => router.delete(`/user/passkeys/${passkey.id}`, { preserveScroll: true, ...visit })),
    });
}
</script>

<template>
    <PageHeader :title="t('Passkeys')" />

    <div class="rounded-2xl border border-kore-border bg-kore-surface p-6">
        <h2 class="text-lg font-semibold tracking-tight">{{ t('Añadir una passkey') }}</h2>
        <p class="mt-1 text-sm text-kore-muted-fg">
            {{
                t(
                    'Una passkey te deja entrar con la huella, la cara o el PIN del dispositivo, sin escribir la contraseña.',
                )
            }}
        </p>

        <KoreAlert
            v-if="!supported"
            type="warning"
            :description="t('Este navegador no admite passkeys.')"
            class="mt-4"
        />
        <KoreAlert v-if="error" type="destructive" live="assertive" :description="error" class="mt-4" />

        <form class="mt-4 flex flex-col gap-3 sm:flex-row sm:items-end" @submit.prevent="register">
            <div class="flex-1">
                <KoreInput
                    v-model="name"
                    :label="t('Nombre del dispositivo')"
                    :placeholder="t('MacBook del trabajo')"
                    :icon="KeyRound"
                    :maxlength="255"
                    :disabled="busy || !supported"
                    required
                />
            </div>

            <KoreButton
                type="submit"
                :icon="KeyRound"
                :loading="busy"
                :disabled="!supported"
                :label="t('Registrar passkey')"
            />
        </form>
    </div>

    <div class="mt-6 rounded-2xl border border-kore-border bg-kore-surface">
        <div class="border-b border-kore-border px-6 py-4">
            <h2 class="text-lg font-semibold tracking-tight">{{ t('Tus passkeys') }}</h2>
        </div>

        <div v-if="passkeys.length === 0" class="px-6 py-10">
            <KoreEmptyState
                title-as="h3"
                :icon="KeyRound"
                :title="t('Todavía no tienes passkeys')"
                :description="t('Registra una para poder entrar sin contraseña desde este dispositivo.')"
            />
        </div>
        <ul v-else class="divide-y divide-kore-border">
            <li
                v-for="passkey in passkeys"
                :key="passkey.id"
                class="flex flex-wrap items-center justify-between gap-4 px-6 py-4"
            >
                <div class="min-w-0">
                    <div class="flex flex-wrap items-center gap-2">
                        <span class="truncate font-medium">{{ passkey.name }}</span>
                        <KoreBadge
                            v-if="passkey.authenticator"
                            size="sm"
                            variant="soft"
                            :label="passkey.authenticator"
                        />
                    </div>
                    <p class="mt-0.5 text-xs text-kore-muted-fg">
                        {{ t('Registrada el :date', { date: dateTime(passkey.created_at) }) }}
                        ·
                        {{
                            passkey.last_used_at
                                ? t('Último uso el :date', { date: dateTime(passkey.last_used_at) })
                                : t('Sin usar todavía')
                        }}
                    </p>
                </div>

                <KoreButton
                    size="sm"
                    variant="outline"
                    color="destructive"
                    :icon="Trash2"
                    :label="t('Eliminar')"
                    :aria-label="t('Eliminar :name', { name: passkey.name })"
                    @click="remove(passkey)"
                />
            </li>
        </ul>
    </div>
</template>
