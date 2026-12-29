import type { Page } from '@playwright/test';

/** Cosas que un navegador sano dice sin que la aplicación falle. */
const NOISE = [
    // Una navegación cancela las peticiones que estaban en vuelo...
    /net::ERR_ABORTED/,
    /Failed to fetch|AbortError|signal is aborted/,
    // La traza de Playwright vuelve a pedir la vista previa de un archivo, y la CSP se lo impide...
    /Connecting to 'blob:[^']+' violates .*connect-src/,
];

/**
 * Hace fallar el test si, por debajo de unas aserciones que pasan, hubo una excepción de JavaScript,
 * un error en consola (también los de la CSP) o una respuesta 5xx.
 */
export class ErrorGuard {
    private readonly errors: string[] = [];
    private readonly allowed: RegExp[] = [];

    watch(page: Page) {
        page.on('pageerror', (error) => this.add(`excepción: ${error.message}`, page));
        page.on('console', (message) => {
            if (message.type() === 'error') {
                this.add(`consola: ${message.text()} ${message.location().url}`, page);
            }
        });
        page.on('response', (response) => {
            if (response.status() >= 500) {
                this.add(`${response.status()} ${response.request().method()} ${response.url()}`, page);
            }
        });
    }

    /** Para el test que provoca el error a propósito. Di cuál: nunca todos. */
    allow(pattern: RegExp) {
        this.allowed.push(pattern);
    }

    unexpected() {
        return this.errors.filter((error) => !this.allowed.some((pattern) => pattern.test(error)));
    }

    private add(error: string, page: Page) {
        if (!NOISE.some((pattern) => pattern.test(error))) {
            this.errors.push(`${error} (en ${page.url()})`);
        }
    }
}
