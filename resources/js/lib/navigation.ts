import {
    Activity,
    BookOpen,
    Braces,
    KeyRound,
    LayoutDashboard,
    type LucideIcon,
    Settings,
    ShieldCheck,
    Ticket,
    UserRound,
    Users,
    Webhook,
} from '@lucide/vue';
import type { Permission } from '@/types';
import type { Toggles } from '@/types/inertia';

export interface NavigationItem {
    group: string;
    label: string;
    href: string;
    icon: LucideIcon;
    permission?: Permission;
    toggle?: keyof Toggles;
    /** Pantallas de operación (`core::operations`). */
    superadmin?: boolean;
}

/** Alimenta la barra lateral y el buscador. Los módulos añaden aquí sus pantallas. */
export const navigation: NavigationItem[] = [
    { group: 'Workspace', label: 'Dashboard', href: '/dashboard', icon: LayoutDashboard, permission: 'dashboard.view' },
    { group: 'Gestión', label: 'Usuarios', href: '/users', icon: Users, permission: 'users.view' },
    { group: 'Gestión', label: 'Ajustes', href: '/settings', icon: Settings, permission: 'settings.manage' },
    {
        group: 'Accesos',
        label: 'Invitaciones',
        href: '/invitations',
        icon: Ticket,
        permission: 'invitations.manage',
        toggle: 'invitations',
    },
    {
        group: 'Integraciones',
        label: 'Webhooks',
        href: '/webhooks',
        icon: Webhook,
        permission: 'webhooks.manage',
        toggle: 'webhooks',
    },
    { group: 'Cuenta', label: 'Mi perfil', href: '/user/profile', icon: UserRound },
    {
        group: 'Cuenta',
        label: 'Verificación en dos pasos',
        href: '/user/two-factor-authentication',
        icon: ShieldCheck,
        toggle: 'two_factor',
    },
    { group: 'Cuenta', label: 'Passkeys', href: '/user/passkeys', icon: KeyRound, toggle: 'passkeys' },
    { group: 'Sistema', label: 'Documentación', href: '/docs', icon: BookOpen, toggle: 'docs' },
    { group: 'Sistema', label: 'API', href: '/api/docs', icon: Braces, toggle: 'api_docs', superadmin: true },
    { group: 'Sistema', label: 'Salud del sistema', href: '/health', icon: Activity, superadmin: true },
];
