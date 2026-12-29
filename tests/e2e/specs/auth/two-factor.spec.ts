import type { Page } from '@playwright/test';
import { expect, test } from '../../fixtures';
import type { Harness } from '../../fixtures/harness';
import { expectFieldError } from '../../pages/app';
import { LoginPage, TwoFactorPage } from '../../pages/auth';
import { totp } from '../../support/totp';
import { DEFAULT_PASSWORD } from '../../support/users';

/** Deja una cuenta con la verificación activada y la sesión abierta en su pantalla. */
async function enable(page: Page, harness: Harness) {
    const { email } = await harness.createUser();
    const twoFactor = new TwoFactorPage(page);

    await harness.loginAs(email);
    await twoFactor.goto();
    const secret = await twoFactor.start();
    await twoFactor.confirm(totp(secret));
    await expect(twoFactor.toast('Verificación en dos pasos activada.')).toBeVisible();

    return { email, secret, twoFactor };
}

test.describe('Verificación en dos pasos', () => {
    test('una vez activada, entrar pide el código', async ({ page, harness }) => {
        const { email, secret, twoFactor } = await enable(page, harness);
        const login = new LoginPage(page);

        await expect(twoFactor.recoveryCodes).toHaveCount(8);
        await twoFactor.logOut();

        await login.login(email, DEFAULT_PASSWORD);
        await expect(page).toHaveURL(/\/two-factor-challenge$/);

        // El código con el que se activó ya no vale: se usa el del periodo siguiente...
        await twoFactor.answer(totp(secret, 1));
        await expect(page).toHaveURL(/\/dashboard$/);
    });

    test('un código de recuperación sirve una sola vez', async ({ page, harness }) => {
        const { email, twoFactor } = await enable(page, harness);
        const login = new LoginPage(page);
        const code = (await twoFactor.recoveryCodes.first().textContent()) ?? '';

        await twoFactor.logOut();
        await login.login(email, DEFAULT_PASSWORD);
        await twoFactor.answerWithRecovery(code);
        await expect(page).toHaveURL(/\/dashboard$/);

        await twoFactor.logOut();
        await login.login(email, DEFAULT_PASSWORD);
        await twoFactor.answerWithRecovery(code);
        await expectFieldError(page, 'Código de recuperación');
        await expect(page).toHaveURL(/\/two-factor-challenge$/);
    });

    test('un código equivocado no la activa, y se puede cancelar', async ({ page, harness }) => {
        const { email } = await harness.createUser();
        const twoFactor = new TwoFactorPage(page);

        await harness.loginAs(email);
        await twoFactor.goto();
        const secret = await twoFactor.start();
        await expect(page.getByRole('img', { name: 'Código QR para la aplicación de autenticación' })).toBeVisible();

        // Cualquiera que no valga ahora, ni en el periodo anterior ni en el siguiente...
        const valid = [-1, 0, 1].map((period) => totp(secret, period));
        await twoFactor.confirm(['111111', '222222', '333333', '444444'].find((code) => !valid.includes(code)) ?? '');
        await expectFieldError(page, 'Código');

        await page.getByRole('button', { name: 'Cancelar' }).click();
        await expect(page.getByRole('button', { name: 'Activar' })).toBeVisible();
    });

    test('se renuevan los códigos de recuperación y se desactiva', async ({ page, harness }) => {
        const { email, twoFactor } = await enable(page, harness);
        const before = await twoFactor.recoveryCodes.allTextContents();

        await page.getByRole('button', { name: 'Generar otros códigos' }).click();
        await expect(twoFactor.toast('Códigos de recuperación renovados.')).toBeVisible();
        const after = await twoFactor.recoveryCodes.allTextContents();
        expect(after).toHaveLength(8);
        expect(after.filter((code) => before.includes(code))).toEqual([]);

        await page.getByRole('button', { name: 'Desactivar' }).click();
        await twoFactor
            .confirmation('¿Desactivar la verificación en dos pasos?')
            .getByRole('button', { name: 'Desactivar' })
            .click();
        await expect(twoFactor.toast('Verificación en dos pasos desactivada.')).toBeVisible();

        await twoFactor.logOut();
        await new LoginPage(page).login(email, DEFAULT_PASSWORD);
        await expect(page).toHaveURL(/\/dashboard$/);
    });
});
