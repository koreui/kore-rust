import { randomBytes, randomInt } from 'node:crypto';

/** La base sólo se vacía al empezar la corrida: todo lo que crea un test lleva un nombre propio. */
function suffix() {
    return randomBytes(5).toString('hex');
}

export function uniqueEmail(prefix = 'cuenta') {
    return `${prefix}-${suffix()}@spec.test`;
}

export function uniqueName(prefix = 'Persona') {
    return `${prefix} ${suffix()}`;
}

/** Cada test sale de su propia IP, y los límites de peticiones de uno no alcanzan a los demás. */
export function uniqueIp() {
    return `10.${randomInt(256)}.${randomInt(256)}.${randomInt(1, 255)}`;
}

export const STRONG_PASSWORD = 'Clave-segura-2026';
