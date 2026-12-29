import { usePage } from '@inertiajs/vue3';
import type { Permission } from '@/types';

/** Sólo decide qué se muestra. Quien autoriza es la policy del servidor. */
export function useCan() {
    const page = usePage();

    return (permission: Permission) => page.props.auth?.permissions.includes(permission) ?? false;
}
