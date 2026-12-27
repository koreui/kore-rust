/** Las cuentas de `database/seeders/e2e.rs`, una por nivel de acceso. Ningún spec las modifica. */
export const SEEDED_USERS = {
    superadmin: { email: 'superadmin@e2e.test', name: 'E2E Superadmin' },
    /** `users.view`, `users.create` y `users.edit`. */
    editor: { email: 'editor@e2e.test', name: 'E2E Editor' },
    /** Sólo `users.view`. */
    viewer: { email: 'viewer@e2e.test', name: 'E2E Viewer' },
    /** Sólo lo que da el rol Usuario. */
    member: { email: 'member@e2e.test', name: 'E2E Member' },
} as const;

export type Role = keyof typeof SEEDED_USERS;

/** Contraseña de las cuentas sembradas y de las que crea el harness si no se le da otra. */
export const DEFAULT_PASSWORD = 'password';

export const SEEDED_INVITATION_CODE = 'E2E-INVITE';
