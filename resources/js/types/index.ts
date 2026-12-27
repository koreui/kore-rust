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
