import type { Page } from '@playwright/test';

/**
 * Un autenticador virtual de Chrome: firma de verdad, y el servidor valida sus credenciales como las
 * de un dispositivo. Vive en `page` y sobrevive a sus navegaciones.
 */
export async function addVirtualAuthenticator(page: Page) {
    const cdp = await page.context().newCDPSession(page);
    await cdp.send('WebAuthn.enable');

    const { authenticatorId } = await cdp.send('WebAuthn.addVirtualAuthenticator', {
        options: {
            protocol: 'ctap2',
            transport: 'internal',
            hasResidentKey: true,
            hasUserVerification: true,
            isUserVerified: true,
            automaticPresenceSimulation: true,
        },
    });

    return {
        credentials: async () => (await cdp.send('WebAuthn.getCredentials', { authenticatorId })).credentials,
        /** Lo que pasa cuando la persona no supera la huella o el PIN. */
        rejectUser: () => cdp.send('WebAuthn.setUserVerified', { authenticatorId, isUserVerified: false }),
    };
}
