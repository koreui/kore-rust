import type { KoreOptions } from '@kore-ui/vue';
import type { Feature } from '@/types/generated/Feature';
import type { Permission } from '@/types/generated/Permission';

export interface AuthUser {
    id: number;
    name: string;
    email: string;
    role: string;
    superadmin: boolean;
    permissions: Permission[];
}

export interface Toggles {
    invitations: boolean;
    passkeys: boolean;
    two_factor: boolean;
    notifications: boolean;
    webhooks: boolean;
    files: boolean;
    docs: boolean;
    api_docs: boolean;
    mx: boolean;
}

/** Un aviso, tal como lo pinta `core::inbox`. */
export interface Notice {
    id: string;
    title: string;
    body: string;
    category: string;
    url: string | null;
    unread: boolean;
    created_at: string;
}

export interface Bell {
    unread: number;
    latest: Notice[];
    poll_seconds: number;
}

declare module '@inertiajs/core' {
    /** `Link` los pasa al elemento, pero no los declara. */
    export interface LinkComponentBaseProps {
        title?: string;
        'aria-label'?: string;
        'aria-current'?: 'page';
    }

    export interface InertiaConfig {
        sharedPageProps: {
            name: string;
            locale: string;
            kore_cookies: KoreOptions['cookies'];
            toggles: Toggles;
            features: Record<Feature, boolean>;
            /** Falta sin sesión, sin correo verificado o con el módulo apagado. */
            bell: Bell | null;
            status: string | null;
            auth: AuthUser | null;
        };
        flashDataType: {
            toast?: { type: string; title: string; description: string };
        };
    }
}
