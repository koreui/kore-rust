import type { Role } from '../support/users';

/**
 * Qué responde cada pantalla a cada perfil. Añadir aquí una pantalla la cubre en
 * `specs/access/rbac.spec.ts` y en `specs/access/smoke.spec.ts` sin escribir un test.
 *
 * Las rutas con parámetros no caben: su acceso lo prueba el spec de su módulo.
 */
export type Profile = 'guest' | Role;

/** Un estado, o adónde redirige. */
type Outcome = 200 | 403 | 404 | '/login' | '/dashboard' | '/user/confirm-password';

export interface Screen {
    path: string;
    /** Su `h1`. */
    heading: string | RegExp;
    access: Record<Profile, Outcome>;
}

export const PROFILES: Profile[] = ['guest', 'member', 'viewer', 'editor', 'superadmin'];

/** Lo que ven los cuatro perfiles con sesión, en orden: member, viewer, editor y superadmin. */
function signedIn(guest: Outcome, ...[member, viewer, editor, superadmin]: [Outcome, Outcome, Outcome, Outcome]) {
    return { guest, member, viewer, editor, superadmin };
}

const everyone = signedIn(200, 200, 200, 200, 200);
const guestsOnly = signedIn(200, '/dashboard', '/dashboard', '/dashboard', '/dashboard');
const anyAccount = signedIn('/login', 200, 200, 200, 200);
const superadminOnly = signedIn('/login', 403, 403, 403, 200);
const missing = signedIn(404, 404, 404, 404, 404);
const withPassword = signedIn(
    '/login',
    '/user/confirm-password',
    '/user/confirm-password',
    '/user/confirm-password',
    '/user/confirm-password',
);

export const SCREENS: Screen[] = [
    { path: '/', heading: 'Una base para aplicaciones en Laravel Rust', access: everyone },
    { path: '/login', heading: 'Iniciar sesión', access: guestsOnly },
    { path: '/register', heading: 'Crear cuenta', access: guestsOnly },
    { path: '/forgot-password', heading: 'Recuperar contraseña', access: guestsOnly },
    { path: '/magic-link', heading: 'Entrar con un código', access: guestsOnly },
    { path: '/dashboard', heading: 'Dashboard', access: anyAccount },
    { path: '/user/profile', heading: 'Mi perfil', access: anyAccount },
    { path: '/user/confirm-password', heading: 'Confirmar contraseña', access: anyAccount },
    { path: '/user/passkeys', heading: 'Passkeys', access: withPassword },
    { path: '/user/two-factor-authentication', heading: 'Verificación en dos pasos', access: withPassword },
    // Quien ya está activo no tiene nada que esperar...
    {
        path: '/account/pending',
        heading: 'Tu cuenta está en revisión',
        access: signedIn('/login', '/dashboard', '/dashboard', '/dashboard', '/dashboard'),
    },
    { path: '/users', heading: 'Usuarios', access: signedIn('/login', 403, 200, 200, 200) },
    { path: '/users/create', heading: 'Crear usuario', access: signedIn('/login', 403, 403, 200, 200) },
    { path: '/invitations', heading: 'Invitaciones', access: superadminOnly },
    { path: '/invitations/create', heading: 'Nueva invitación', access: superadminOnly },
    { path: '/settings', heading: 'Ajustes', access: superadminOnly },
    { path: '/webhooks', heading: 'Webhooks', access: superadminOnly },
    { path: '/webhooks/create', heading: 'Crear endpoint', access: superadminOnly },
    { path: '/notifications', heading: 'Notificaciones', access: anyAccount },
    { path: '/notifications/preferences', heading: 'Preferencias de notificación', access: anyAccount },
    { path: '/health', heading: 'Salud del sistema', access: superadminOnly },
    { path: '/api/docs', heading: 'Kore API', access: { ...superadminOnly, guest: 403 } },
    { path: '/docs', heading: 'Documentación de Kore Rust', access: everyone },
    { path: '/docs/modules/users', heading: 'Users', access: everyone },
    // Apagadas en `.env.e2e`, o sólo de `APP_ENV=local`: no pueden dejar rutas sueltas...
    { path: '/pdf/preview', heading: '', access: missing },
    { path: '/pdf/preview/download', heading: '', access: missing },
    // Sin HEALTH_SECRET_TOKEN no responde a nadie...
    { path: '/health/json', heading: '', access: signedIn(403, 403, 403, 403, 403) },
    { path: '/dev/switch-account', heading: '', access: missing },
    { path: '/auth/google/redirect', heading: '', access: missing },
];

/** El `role` de la fixture para un perfil. */
export function roleOf(profile: Profile): Role | null {
    return profile === 'guest' ? null : profile;
}
