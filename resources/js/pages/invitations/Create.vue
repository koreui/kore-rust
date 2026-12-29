<script setup lang="ts">
import { Link, useForm } from '@inertiajs/vue3';
import { KoreButton, KoreCard, KoreClipboard, KoreInput, KoreSelect, provideKoreErrors } from '@kore-ui/vue';
import { Check, List } from '@lucide/vue';
import PageHeader from '@/components/PageHeader.vue';
import AppLayout from '@/layouts/AppLayout.vue';
import { useT } from '@/lib/t';
import type { Role, RoleChoice } from '@/types';

defineOptions({ layout: AppLayout });

defineProps<{ roles: RoleChoice[]; created: string | null }>();

const t = useT();
const form = useForm({
    role: 'Usuario' as Role,
    max_uses: '',
    expires_at: '',
    note: '',
});

provideKoreErrors(() => form.errors);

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
    <PageHeader :title="t('Nueva invitación')" />

    <div class="space-y-6">
        <KoreCard
            v-if="created"
            :title="t('Código listo para repartir')"
            title-as="h2"
            :subtitle="t('Cópialo ahora: quien lo reciba lo escribirá al crear su cuenta.')"
        >
            <div class="space-y-4">
                <KoreClipboard :text="created" :label="t('Código')" class="w-full" />

                <div class="flex flex-wrap gap-2">
                    <KoreButton
                        :as="Link"
                        href="/invitations"
                        variant="ghost"
                        :icon="List"
                        :label="t('Ver todas las invitaciones')"
                    />
                </div>
            </div>
        </KoreCard>

        <form @submit.prevent="submit">
            <KoreCard
                :title="t('Nueva invitación')"
                title-as="h2"
                :subtitle="t('Quien use este código creará su cuenta con el rol que elijas aquí.')"
            >
                <div class="space-y-6">
                    <KoreSelect
                        v-model="form.role"
                        name="role"
                        :label="t('Rol de quien se registre')"
                        :options="roles.map(({ value, label }) => ({ value, label: t(label) }))"
                        native
                        required
                    />

                    <div class="grid grid-cols-1 gap-4 md:grid-cols-2">
                        <KoreInput
                            v-model="form.max_uses"
                            name="max_uses"
                            type="number"
                            min="1"
                            max="10000"
                            :label="t('Límite de registros')"
                            :hint="t('En blanco, sin límite.')"
                        />
                        <KoreInput
                            v-model="form.expires_at"
                            name="expires_at"
                            type="datetime-local"
                            :label="t('Caduca el')"
                            :hint="t('En blanco, no caduca.')"
                        />
                    </div>

                    <KoreInput
                        v-model="form.note"
                        name="note"
                        :maxlength="255"
                        :label="t('Nota')"
                        :hint="t('Para qué es este código. Sólo lo ve quien gestiona las invitaciones.')"
                    />
                </div>

                <template #footer>
                    <div class="flex justify-end gap-2">
                        <KoreButton :as="Link" href="/invitations" variant="ghost" :label="t('Cancelar')" />
                        <KoreButton
                            type="submit"
                            :icon="Check"
                            :label="t('Crear invitación')"
                            :loading="form.processing"
                        />
                    </div>
                </template>
            </KoreCard>
        </form>
    </div>
</template>
