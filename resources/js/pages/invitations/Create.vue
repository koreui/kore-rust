<script setup lang="ts">
import { Link, useForm } from '@inertiajs/vue3';
import Button from '@/components/Button.vue';
import Card from '@/components/Card.vue';
import CopyButton from '@/components/CopyButton.vue';
import SelectField from '@/components/SelectField.vue';
import TextField from '@/components/TextField.vue';
import AppLayout from '@/layouts/AppLayout.vue';
import { buttonClass } from '@/lib/button';
import { useT } from '@/lib/t';
import type { Role, RoleChoice } from '@/types';

defineProps<{ roles: RoleChoice[]; created: string | null }>();

const t = useT();
const form = useForm({
    role: 'Usuario' as Role,
    max_uses: '',
    expires_at: '',
    note: '',
});

function submit() {
    // `datetime-local` no lleva zona: se manda el instante según la de quien lo escribe.
    form.transform(({ role, max_uses, expires_at, note }) => ({
        role,
        max_uses: max_uses === '' ? null : Number(max_uses),
        expires_at: expires_at === '' ? null : new Date(expires_at).toISOString(),
        note: note === '' ? null : note,
    })).post('/invitations', { onSuccess: () => form.reset() });
}
</script>

<template>
    <AppLayout :title="t('Nueva invitación')">
        <Card
            v-if="created"
            :title="t('Código listo para repartir')"
            :description="t('Cópialo ahora: quien lo reciba lo escribirá al crear su cuenta.')"
        >
            <div class="flex flex-wrap items-center gap-3">
                <code class="text-lg font-semibold">{{ created }}</code>
                <CopyButton :value="created" />
            </div>
            <Link href="/invitations" class="justify-self-start text-sm text-accent underline">
                {{ t('Ver todas las invitaciones') }}
            </Link>
        </Card>

        <form class="grid max-w-xl gap-5" @submit.prevent="submit">
            <p class="text-sm text-muted">
                {{ t('Quien use este código creará su cuenta con el rol que elijas aquí.') }}
            </p>
            <SelectField v-model="form.role" :label="t('Rol de quien se registre')" :error="form.errors.role">
                <option v-for="{ value, label } in roles" :key="value" :value="value">{{ t(label) }}</option>
            </SelectField>
            <div class="grid gap-5 sm:grid-cols-2">
                <TextField
                    v-model="form.max_uses"
                    :label="t('Límite de registros')"
                    type="number"
                    :min="1"
                    :max="10000"
                    :hint="t('En blanco, sin límite.')"
                    :error="form.errors.max_uses"
                />
                <TextField
                    v-model="form.expires_at"
                    :label="t('Caduca el')"
                    type="datetime-local"
                    :hint="t('En blanco, no caduca.')"
                    :error="form.errors.expires_at"
                />
            </div>
            <TextField
                v-model="form.note"
                :label="t('Nota')"
                :maxlength="255"
                :hint="t('Para qué es este código. Sólo lo ve quien gestiona las invitaciones.')"
                :error="form.errors.note"
            />
            <div class="flex gap-3">
                <Button type="submit" :disabled="form.processing">{{ t('Crear invitación') }}</Button>
                <Link href="/invitations" :class="buttonClass('secondary')">{{ t('Cancelar') }}</Link>
            </div>
        </form>
    </AppLayout>
</template>
