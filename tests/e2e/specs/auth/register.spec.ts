import { expect, test } from '../../fixtures';
import { expectFieldError } from '../../pages/app';
import { RegisterPage } from '../../pages/auth';
import { STRONG_PASSWORD, uniqueEmail, uniqueName } from '../../support/data';

test.describe('Registro', () => {
    test('la cuenta nueva verifica su correo con el enlace que recibe', async ({ page, harness }) => {
        const register = new RegisterPage(page);
        const name = uniqueName('Nueva');
        const email = uniqueEmail('registro');

        await register.goto();
        await register.register({ name, email, password: STRONG_PASSWORD });

        await expect(page).toHaveURL(/\/email\/verify$/);
        await expect(page.getByText(`Enviamos a ${email} un enlace de verificación`)).toBeVisible();

        // Hasta verificarlo no se pasa de ahí...
        await page.goto('/dashboard');
        await expect(page).toHaveURL(/\/email\/verify$/);

        const { links } = await harness.mailTo(email);
        await page.goto(links.find((link) => link.includes('/email/verify/')) ?? '');

        await expect(page).toHaveURL(/\/dashboard/);
        await expect(page.getByText(`Hola, ${name}`)).toBeVisible();
    });

    test('se puede pedir otro enlace de verificación', async ({ page }) => {
        const register = new RegisterPage(page);

        await register.goto();
        await register.register({ name: uniqueName(), email: uniqueEmail('reenvio'), password: STRONG_PASSWORD });
        await page.getByRole('button', { name: 'Reenviar email de verificación' }).click();

        await expect(register.notice('Te enviamos un nuevo enlace.')).toBeVisible();
    });

    test('una contraseña corta no registra', async ({ page }) => {
        const register = new RegisterPage(page);

        await register.goto();
        await register.register({ name: uniqueName(), email: uniqueEmail('corta'), password: 'abc123' });

        await expectFieldError(page, 'Contraseña');
        await expect(page).toHaveURL(/\/register$/);
    });

    test('una confirmación distinta no registra', async ({ page }) => {
        const register = new RegisterPage(page);

        await register.goto();
        await register.register({
            name: uniqueName(),
            email: uniqueEmail('distinta'),
            password: STRONG_PASSWORD,
            confirmation: `${STRONG_PASSWORD}-otra`,
        });

        await expectFieldError(page, 'Contraseña');
        await expect(page).toHaveURL(/\/register$/);
    });

    test('un correo que ya tiene cuenta no se repite', async ({ page, harness }) => {
        const { email } = await harness.createUser({ email: uniqueEmail('duplicado') });
        const register = new RegisterPage(page);

        await register.goto();
        await register.register({ name: uniqueName(), email, password: STRONG_PASSWORD });

        await expectFieldError(page, 'Correo electrónico');
        await expect(page).toHaveURL(/\/register$/);
    });
});
