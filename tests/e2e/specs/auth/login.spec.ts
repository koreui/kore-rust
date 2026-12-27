import { expect, test } from '../../fixtures';
import { expectFieldError } from '../../pages/app';
import { LoginPage } from '../../pages/auth';
import { uniqueEmail, uniqueName } from '../../support/data';
import { DEFAULT_PASSWORD } from '../../support/users';

test.describe('Login', () => {
    test('con credenciales válidas entra al dashboard', async ({ page, harness }) => {
        const name = uniqueName();
        const { email } = await harness.createUser({ name });
        const login = new LoginPage(page);

        await login.goto();
        await login.login(email, DEFAULT_PASSWORD);

        await expect(page).toHaveURL(/\/dashboard$/);
        await expect(page.getByText(`Hola, ${name}`)).toBeVisible();
    });

    test('con credenciales inválidas muestra el error y vacía la contraseña', async ({ page }) => {
        const email = uniqueEmail('desconocido');
        const login = new LoginPage(page);

        await login.goto();
        await login.login(email, 'incorrecta');

        await expectFieldError(page, 'Correo electrónico', 'Estas credenciales no coinciden con nuestros registros.');
        await expect(page).toHaveURL(/\/login$/);
        await expect(page.getByLabel('Correo electrónico')).toHaveValue(email);
        await expect(page.getByLabel('Contraseña', { exact: true })).toHaveValue('');
    });

    test('demasiados intentos seguidos piden esperar', async ({ page, harness }) => {
        const { email } = await harness.createUser();
        const login = new LoginPage(page);
        const field = page.getByLabel('Correo electrónico');

        await login.goto();

        for (let attempt = 0; attempt < 5; attempt++) {
            const answered = page.waitForResponse((response) => response.request().method() === 'POST');
            await login.login(email, 'incorrecta');
            await answered;
            await expect(login.submit).toBeEnabled();
        }

        await login.login(email, DEFAULT_PASSWORD);

        await expect(field).toHaveAccessibleDescription(/segundos/);
        await expect(page).toHaveURL(/\/login$/);
    });

    test('la contraseña se puede ver mientras se escribe', async ({ page }) => {
        const login = new LoginPage(page);
        const password = page.getByLabel('Contraseña', { exact: true });

        await login.goto();
        await password.fill('secreta');
        await expect(password).toHaveAttribute('type', 'password');

        await page.getByRole('button', { name: 'Mostrar' }).click();
        await expect(password).toHaveAttribute('type', 'text');
    });

    test('cerrar sesión corta el acceso', async ({ page, harness }) => {
        const { email } = await harness.createUser();
        await harness.loginAs(email);
        await page.goto('/dashboard');

        await new LoginPage(page).logOut();

        await page.goto('/dashboard');
        await expect(page).toHaveURL(/\/login$/);
    });

    test('quien llega sin sesión vuelve a la pantalla que pedía', async ({ page, harness }) => {
        const { email } = await harness.createUser();
        const login = new LoginPage(page);

        await page.goto('/notifications/preferences');
        await expect(login.heading).toBeVisible();
        await login.login(email, DEFAULT_PASSWORD);

        await expect(page).toHaveURL(/\/notifications\/preferences$/);
    });

    test('«Mantener la sesión iniciada» sobrevive a la cookie de sesión', async ({ page, harness }) => {
        const { email } = await harness.createUser();
        const login = new LoginPage(page);

        await login.goto();
        await page.getByLabel('Mantener la sesión iniciada').check();
        await login.login(email, DEFAULT_PASSWORD);
        await expect(page).toHaveURL(/\/dashboard$/);

        await page.context().clearCookies({ name: /session/ });
        await page.goto('/dashboard');

        await expect(page).toHaveURL(/\/dashboard$/);
    });
});
