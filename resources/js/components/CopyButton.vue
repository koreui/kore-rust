<script setup lang="ts">
import { Check, Copy } from '@lucide/vue';
import { ref } from 'vue';
import Button from '@/components/Button.vue';
import { useT } from '@/lib/t';

const { value } = defineProps<{ value: string }>();

const t = useT();
const copied = ref(false);

async function copy() {
    await navigator.clipboard.writeText(value);
    copied.value = true;
    setTimeout(() => (copied.value = false), 2000);
}
</script>

<template>
    <Button variant="secondary" @click="copy">
        <component :is="copied ? Check : Copy" aria-hidden="true" class="mr-2 size-4" />
        {{ copied ? t('Copiado') : t('Copiar') }}
    </Button>
</template>
