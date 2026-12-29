import type { AccountStatus } from '@/types/generated/AccountStatus';
import type { Permission } from '@/types/generated/Permission';
import type { Role } from '@/types/generated/Role';

export type { Permission, Role };

export interface Choice<T extends string> {
    value: T;
    label: string;
}

export interface RoleChoice extends Choice<Role> {
    permissions: Permission[];
}

/** El estado de una cuenta, en la ficha del usuario. */
export interface AccountState {
    value: AccountStatus;
    label: string;
    can_change: boolean;
}

export interface PageLink {
    url: string | null;
    label: string;
    active: boolean;
}

export interface Paginated<T> {
    data: T[];
    links: PageLink[];
    total: number;
    per_page: number;
    from: number | null;
    to: number | null;
}

/** El archivo vigente de un hueco de `SlotUpload`. */
export interface CurrentFile {
    name: string;
    size: number;
    url: string | null;
}

/** Lo que responde `/mx/postal-codes/{code}`. */
export interface PostalCode {
    postal_code: string;
    state: { code: string; name: string };
    municipality: string;
    city: string | null;
    settlements: { name: string; type: string }[];
}

export type BadgeColor = 'neutral' | 'accent' | 'success' | 'warning' | 'danger';
