<script setup lang="ts">
import { Passkeys } from '@laravel/passkeys';
import { ref } from 'vue';
import Alert from '@/components/Alert.vue';
import Button from '@/components/Button.vue';
import { usePasskeyError } from '@/lib/passkeys';
import { useT } from '@/lib/t';

const t = useT();
const describe = usePasskeyError();
const busy = ref(false);
const error = ref<string | null>(null);

async function signIn() {
    busy.value = true;
    error.value = null;

    try {
        const { redirect } = await Passkeys.verify();
        window.location.assign(redirect ?? '/dashboard');
    } catch (reason) {
        error.value = describe(reason);
        busy.value = false;
    }
}
</script>

<template>
    <div class="grid gap-2">
        <Button variant="secondary" :disabled="busy" @click="signIn">{{ t('Entrar con passkey') }}</Button>
        <Alert v-if="error" type="danger">{{ error }}</Alert>
    </div>
</template>
