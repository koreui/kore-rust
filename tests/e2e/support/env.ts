import { fileURLToPath } from 'node:url';

export const root = fileURLToPath(new URL('../../..', import.meta.url));

const url = process.env.APP_URL;

if (!url || process.env.E2E_HARNESS !== 'true') {
    throw new Error(
        'Falta el entorno de la suite. Lánzala con «npm run e2e» o «npm run manual», no con Playwright a secas.',
    );
}

export const server = {
    url,
    /** El servidor hereda el entorno que cargó el script: es la misma base que se acaba de sembrar. */
    playwright: {
        command: process.env.E2E_SERVER ?? 'cargo run --quiet',
        cwd: root,
        url: `${url}/up`,
        reuseExistingServer: false,
        timeout: 60_000,
        gracefulShutdown: { signal: 'SIGTERM', timeout: 5_000 },
    } as const,
};
