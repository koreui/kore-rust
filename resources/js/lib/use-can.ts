import { usePage } from '@inertiajs/react';
import type { Permission } from '@/types';

/** Sólo decide qué se muestra. Quien autoriza es la policy del servidor. */
export function useCan() {
    const { auth } = usePage().props;

    return (permission: Permission) => auth?.permissions.includes(permission) ?? false;
}
