import { expect, test } from '../../fixtures';
import { expectFieldError } from '../../pages/app';
import { MagicLinkPage } from '../../pages/auth';
import { uniqueEmail, uniqueName } from '../../support/data';

test.describe('Entrar con un código por correo', () => {
    test('con el código del correo se entra al dashboard', async ({ page, harness }) => {
        const name = uniqueName();
        const { email } = await harness.createUser({ name });
        const magic = new MagicLinkPage(page);

        await magic.goto();
        await magic.requestCode(email);
        await expect(magic.code).toBeVisible();

        const { otp } = await harness.mailTo(email);
        expect(otp).toMatch(/^\d{6}$/);
        await magic.submitCode(otp ?? '');

        await expect(page).toHaveURL(/\/dashboard$/);
        await expect(page.getByText(`Hola, ${name}`)).toBeVisible();
    });

    test('un correo sin cuenta ve exactamente lo mismo', async ({ page }) => {
        const magic = new MagicLinkPage(page);
        const email = uniqueEmail('nadie');

        await magic.goto();
        await magic.requestCode(email);

        await expect(magic.code).toBeVisible();
        await expect(magic.sendCode).toBeHidden();
        await expect(page.getByText(`Si ${email} tiene una cuenta, le enviamos un código`)).toBeVisible();
    });

    test('un código incorrecto no autentica', async ({ page, harness }) => {
        const { email } = await harness.createUser();
        const magic = new MagicLinkPage(page);

        await magic.goto();
        await magic.requestCode(email);
        const { otp } = await harness.mailTo(email);
        await magic.submitCode(otp === '000000' ? '111111' : '000000');

        await expectFieldError(page, 'Código');
        await expect(page).toHaveURL(/\/magic-link$/);
    });

    test('se puede cambiar el correo después de pedir el código', async ({ page }) => {
        const magic = new MagicLinkPage(page);

        await magic.goto();
        await magic.requestCode(uniqueEmail('errata'));
        await page.getByRole('button', { name: 'Pedir otro código o cambiar el correo' }).click();

        await expect(magic.sendCode).toBeVisible();
        const corrected = uniqueEmail('corregido');
        await magic.requestCode(corrected);
        await expect(page.getByText(corrected)).toBeVisible();
    });

    test('el enlace de vuelta lleva al login', async ({ page }) => {
        await new MagicLinkPage(page).goto();
        await page.getByRole('link', { name: 'Volver al inicio de sesión' }).click();

        await expect(page).toHaveURL(/\/login$/);
    });
});
