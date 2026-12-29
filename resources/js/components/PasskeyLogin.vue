<script setup lang="ts">
import { Passkeys } from '@laravel/passkeys';
import { KoreAlert } from '@kore-ui/vue';
import { KeyRound } from '@lucide/vue';
import { ref } from 'vue';
import AuthOption from '@/components/AuthOption.vue';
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
    <div>
        <AuthOption :disabled="busy" @click="signIn">
            <KeyRound aria-hidden="true" class="size-4" />
            {{ t('Entrar con passkey') }}
        </AuthOption>
        <KoreAlert v-if="error" type="destructive" live="assertive" :description="error" class="mt-2" />
    </div>
</template>
