<script setup lang="ts">
import { Link, useForm, usePage } from '@inertiajs/vue3';
import { KoreButton, KoreCard, KoreInput, KorePassword, KoreSelect, provideKoreErrors } from '@kore-ui/vue';
import { Check } from '@lucide/vue';
import { computed } from 'vue';
import AccountStatusCard from '@/components/AccountStatusCard.vue';
import PageHeader from '@/components/PageHeader.vue';
import PermissionGroup from '@/components/PermissionGroup.vue';
import SlotUpload from '@/components/SlotUpload.vue';
import AppLayout from '@/layouts/AppLayout.vue';
import { useT } from '@/lib/t';
import { useCan } from '@/lib/use-can';
import type { AccountState, Choice, CurrentFile, Permission, Role, RoleChoice } from '@/types';

defineOptions({ layout: AppLayout });

interface Props {
    user: { id: number; name: string; email: string; role: Role; permissions: Permission[] } | null;
    /** Sólo llega al editar y con `AUTH_INVITATIONS` encendido. */
    status: AccountState | null;
    avatar: CurrentFile | null;
    roles: RoleChoice[];
    permissions: { module: string; permissions: Choice<Permission>[] }[];
}

const { user, roles } = defineProps<Props>();

const page = usePage();
const t = useT();
const can = useCan();
const form = useForm({
    name: user?.name ?? '',
    email: user?.email ?? '',
    password: '',
    password_confirmation: '',
    role: user?.role ?? ('Usuario' as Role),
    permissions: user?.permissions ?? ([] as Permission[]),
});

provideKoreErrors(() => form.errors);

const fromRole = computed(() => roles.find(({ value }) => value === form.role)?.permissions ?? []);
const permissionsError = computed(
    () => Object.entries(form.errors).find(([field]) => field.startsWith('permissions'))?.[1],
);

function submit() {
    if (user) {
        form.put(`/users/${user.id}`);
    } else {
        form.post('/users');
    }
}

function toggle(changed: Permission[], checked: boolean) {
    const others = form.permissions.filter((permission) => !changed.includes(permission));

    form.permissions = checked ? [...others, ...changed] : others;
}
</script>

<template>
    <PageHeader :title="user ? t('Editar usuario') : t('Nuevo usuario')" />

    <div v-if="user && status" class="mb-6">
        <AccountStatusCard :user-id="user.id" :status="status" />
    </div>

    <form @submit.prevent="submit">
        <KoreCard :title="user ? t('Editar usuario') : t('Crear usuario')" title-as="h2">
            <div class="space-y-6">
                <SlotUpload
                    v-if="user && page.props.toggles.files"
                    :action="`/users/${user.id}/avatar`"
                    :current="avatar"
                    :label="t('Foto de perfil')"
                    :hint="t('PNG, JPG o WebP. Máximo 2 MB.')"
                    accept="image/png,image/jpeg,image/webp"
                    :max-kilobytes="2048"
                    :save-label="t('Guardar foto')"
                />

                <div class="grid grid-cols-1 gap-4 md:grid-cols-2">
                    <KoreInput v-model="form.name" name="name" :label="t('Nombre')" autocomplete="off" required />
                    <KoreInput
                        v-model="form.email"
                        name="email"
                        type="email"
                        :label="t('Email')"
                        autocomplete="off"
                        required
                    />
                </div>

                <div class="grid grid-cols-1 gap-4 md:grid-cols-2">
                    <KorePassword
                        v-model="form.password"
                        name="password"
                        :label="t('Contraseña')"
                        autocomplete="new-password"
                        :required="!user"
                        :placeholder="user ? t('Dejar en blanco para no cambiar') : undefined"
                        :hint="
                            user
                                ? t('Cambiarla cierra sus sesiones.')
                                : t('Al menos 10 caracteres, con letras y números.')
                        "
                    />
                    <KorePassword
                        v-model="form.password_confirmation"
                        name="password_confirmation"
                        :label="t('Confirmar contraseña')"
                        autocomplete="new-password"
                        :required="!user || form.password !== ''"
                    />
                </div>

                <KoreSelect
                    v-model="form.role"
                    name="role"
                    :label="t('Rol')"
                    :options="roles.map(({ value, label }) => ({ value, label: t(label) }))"
                    native
                />

                <fieldset :aria-describedby="permissionsError ? 'permissions-error' : undefined">
                    <legend class="text-sm font-medium">{{ t('Permisos') }}</legend>
                    <p class="mt-1 text-sm text-kore-muted-fg">
                        {{ t('Los del rol vienen marcados y no se quitan de uno en uno. Puedes sumar otros.') }}
                    </p>
                    <div class="mt-2 divide-y divide-kore-border rounded-md border border-kore-border">
                        <PermissionGroup
                            v-for="group in permissions"
                            :key="group.module"
                            v-bind="group"
                            :is-checked="(value) => fromRole.includes(value) || form.permissions.includes(value)"
                            :is-editable="(value) => !fromRole.includes(value) && can(value)"
                            @toggle="toggle"
                        />
                    </div>
                    <p
                        v-if="permissionsError"
                        id="permissions-error"
                        role="alert"
                        class="mt-2 text-sm text-kore-destructive-text"
                    >
                        {{ permissionsError }}
                    </p>
                </fieldset>
            </div>

            <template #footer>
                <div class="flex justify-end gap-2">
                    <KoreButton :as="Link" href="/users" variant="ghost" :label="t('Cancelar')" />
                    <KoreButton type="submit" :icon="Check" :label="t('Guardar')" :loading="form.processing" />
                </div>
            </template>
        </KoreCard>
    </form>
</template>
