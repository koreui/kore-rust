<script setup lang="ts">
import { Link, useForm, usePage } from '@inertiajs/vue3';
import { computed } from 'vue';
import AccountStatusCard from '@/components/AccountStatusCard.vue';
import Button from '@/components/Button.vue';
import PermissionGroup from '@/components/PermissionGroup.vue';
import SelectField from '@/components/SelectField.vue';
import SlotUpload from '@/components/SlotUpload.vue';
import TextField from '@/components/TextField.vue';
import AppLayout from '@/layouts/AppLayout.vue';
import { buttonClass } from '@/lib/button';
import { useT } from '@/lib/t';
import { useCan } from '@/lib/use-can';
import type { AccountState, Choice, CurrentFile, Permission, Role, RoleChoice } from '@/types';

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
    <AppLayout :title="user ? t('Editar usuario') : t('Crear usuario')">
        <SlotUpload
            v-if="user && page.props.toggles.files"
            :action="`/users/${user.id}/avatar`"
            :current="avatar"
            :label="t('Foto de perfil')"
            :hint="t('PNG, JPG o WebP de hasta 2 MB.')"
            accept="image/png,image/jpeg,image/webp"
            :max-kilobytes="2048"
            class="mb-8 max-w-xl"
        />

        <div v-if="user && status" class="max-w-xl">
            <AccountStatusCard :user-id="user.id" :status="status" />
        </div>

        <form class="grid max-w-xl gap-5" @submit.prevent="submit">
            <TextField v-model="form.name" :label="t('Nombre')" autocomplete="off" required :error="form.errors.name" />
            <TextField
                v-model="form.email"
                :label="t('Correo electrónico')"
                type="email"
                autocomplete="off"
                required
                :error="form.errors.email"
            />
            <TextField
                v-model="form.password"
                :label="t('Contraseña')"
                type="password"
                autocomplete="new-password"
                :required="!user"
                :hint="
                    user
                        ? t('Déjala vacía para conservar la actual. Cambiarla cierra sus sesiones.')
                        : t('Al menos 10 caracteres, con letras y números.')
                "
                :error="form.errors.password"
            />
            <TextField
                v-model="form.password_confirmation"
                :label="t('Repite la contraseña')"
                type="password"
                autocomplete="new-password"
                :required="!user || form.password !== ''"
            />
            <SelectField v-model="form.role" :label="t('Rol')" :error="form.errors.role">
                <option v-for="{ value, label } in roles" :key="value" :value="value">{{ t(label) }}</option>
            </SelectField>

            <fieldset class="grid gap-2">
                <legend class="mb-1 text-sm font-medium">{{ t('Permisos') }}</legend>
                <p class="text-sm text-muted">
                    {{ t('Los del rol vienen marcados y no se quitan de uno en uno. Puedes sumar otros.') }}
                </p>
                <div class="divide-y divide-line rounded-md border border-line bg-surface">
                    <PermissionGroup
                        v-for="group in permissions"
                        :key="group.module"
                        v-bind="group"
                        :is-checked="(value) => fromRole.includes(value) || form.permissions.includes(value)"
                        :is-editable="(value) => !fromRole.includes(value) && can(value)"
                        @toggle="toggle"
                    />
                </div>
                <p v-if="permissionsError" class="text-sm text-danger">{{ permissionsError }}</p>
            </fieldset>

            <div class="flex gap-3">
                <Button type="submit" :disabled="form.processing">{{ t('Guardar') }}</Button>
                <Link href="/users" :class="buttonClass('secondary')">{{ t('Cancelar') }}</Link>
            </div>
        </form>
    </AppLayout>
</template>
