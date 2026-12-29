<script setup lang="ts">
import { router } from '@inertiajs/vue3';
import { Passkeys as Client, ServerError } from '@laravel/passkeys';
import { ref, shallowRef } from 'vue';
import Alert from '@/components/Alert.vue';
import Badge from '@/components/Badge.vue';
import Button from '@/components/Button.vue';
import Card from '@/components/Card.vue';
import ConfirmDialog from '@/components/ConfirmDialog.vue';
import EmptyState from '@/components/EmptyState.vue';
import TextField from '@/components/TextField.vue';
import AppLayout from '@/layouts/AppLayout.vue';
import { useDateTime } from '@/lib/dates';
import { usePasskeyError } from '@/lib/passkeys';
import { useT } from '@/lib/t';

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
const name = ref('');
const busy = ref(false);
const error = ref<string | null>(null);
const deleting = shallowRef<Passkey | null>(null);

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

function remove() {
    if (deleting.value) {
        router.delete(`/user/passkeys/${deleting.value.id}`, { preserveScroll: true });
    }
}
</script>

<template>
    <AppLayout :title="t('Passkeys')">
        <Card
            :title="t('Añadir una passkey')"
            :description="
                t(
                    'Una passkey te deja entrar con la huella, la cara o el PIN del dispositivo, sin escribir la contraseña.',
                )
            "
        >
            <Alert v-if="error" type="danger">{{ error }}</Alert>
            <form class="grid max-w-xl items-end gap-4 sm:grid-cols-[1fr_auto]" @submit.prevent="register">
                <TextField
                    v-model="name"
                    :label="t('Nombre del dispositivo')"
                    :placeholder="t('MacBook del trabajo')"
                    :maxlength="255"
                    required
                />
                <Button type="submit" :disabled="busy">{{ t('Registrar passkey') }}</Button>
            </form>
        </Card>

        <EmptyState v-if="passkeys.length === 0" :title="t('Todavía no tienes passkeys')">
            {{ t('Registra una para poder entrar sin contraseña desde este dispositivo.') }}
        </EmptyState>
        <Card v-else :title="t('Tus passkeys')">
            <ul class="divide-y divide-line">
                <li
                    v-for="passkey in passkeys"
                    :key="passkey.id"
                    class="flex flex-wrap items-center justify-between gap-3 py-3"
                >
                    <div class="min-w-0">
                        <p class="flex flex-wrap items-center gap-2 font-medium">
                            <span class="truncate">{{ passkey.name }}</span>
                            <Badge v-if="passkey.authenticator">{{ passkey.authenticator }}</Badge>
                        </p>
                        <p class="text-sm text-muted">
                            {{ t('Registrada el :date', { date: dateTime(passkey.created_at) }) }}
                            ·
                            {{
                                passkey.last_used_at
                                    ? t('Último uso el :date', { date: dateTime(passkey.last_used_at) })
                                    : t('Sin usar todavía')
                            }}
                        </p>
                    </div>
                    <Button
                        variant="danger"
                        :aria-label="t('Eliminar :name', { name: passkey.name })"
                        @click="deleting = passkey"
                    >
                        {{ t('Eliminar') }}
                    </Button>
                </li>
            </ul>
        </Card>

        <ConfirmDialog
            :open="deleting !== null"
            :title="t('¿Eliminar la passkey «:name»?', { name: deleting?.name ?? '' })"
            :description="t('El dispositivo dejará de servir para entrar.')"
            :confirm-label="t('Eliminar')"
            @confirm="remove"
            @close="deleting = null"
        />
    </AppLayout>
</template>
