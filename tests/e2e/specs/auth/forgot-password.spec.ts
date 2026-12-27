import { expect, test } from '../../fixtures';
import { LoginPage } from '../../pages/auth';
import { STRONG_PASSWORD, uniqueEmail } from '../../support/data';

const SENT = 'Si ese correo tiene una cuenta, te enviamos un enlace';

test.describe('Recuperar contraseña', () => {
    test('el enlace del correo deja fijar una nueva', async ({ page, harness }) => {
        const { email } = await harness.createUser({ email: uniqueEmail('reset') });
        const login = new LoginPage(page);

        await page.goto('/forgot-password');
        await page.getByLabel('Correo electrónico').fill(email);
        await page.getByRole('button', { name: 'Enviar enlace' }).click();
        await expect(login.toast(SENT)).toBeVisible();

        const { links } = await harness.mailTo(email);
        await page.goto(links.find((link) => link.includes('/reset-password/')) ?? '');
        await expect(page.getByLabel('Correo electrónico')).toHaveValue(email);

        await page.getByLabel('Nueva contraseña').fill(STRONG_PASSWORD);
        await page.getByLabel('Confirmar contraseña').fill(STRONG_PASSWORD);
        await page.getByRole('button', { name: 'Restablecer contraseña' }).click();

        await expect(login.toast('Contraseña restablecida. Ya puedes entrar.')).toBeVisible();
        await login.login(email, STRONG_PASSWORD);
        await expect(page).toHaveURL(/\/dashboard$/);
    });

    test('un correo sin cuenta recibe la misma respuesta', async ({ page }) => {
        await page.goto('/forgot-password');
        await page.getByLabel('Correo electrónico').fill(uniqueEmail('nadie'));
        await page.getByRole('button', { name: 'Enviar enlace' }).click();

        await expect(new LoginPage(page).toast(SENT)).toBeVisible();
    });

    test('el enlace de vuelta lleva al login', async ({ page }) => {
        await page.goto('/forgot-password');
        await page.getByRole('link', { name: 'Volver al inicio de sesión' }).click();

        await expect(page).toHaveURL(/\/login$/);
    });
});
