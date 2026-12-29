import { expect, test } from '../../fixtures';
import { expectFieldError } from '../../pages/app';
import { confirmPassword, LoginPage, PasskeysPage } from '../../pages/auth';
import { uniqueName } from '../../support/data';
import { addVirtualAuthenticator } from '../../support/webauthn';

test.describe('Passkeys', () => {
    test('se registra una y se entra con ella sin contraseña', async ({ page, harness }) => {
        const name = uniqueName();
        const { email } = await harness.createUser({ name });
        const authenticator = await addVirtualAuthenticator(page);
        const passkeys = new PasskeysPage(page);
        const login = new LoginPage(page);
        const device = uniqueName('Portátil');

        await harness.loginAs(email);
        await passkeys.goto();
        await expect(passkeys.empty).toBeVisible();

        await passkeys.register(device);
        await expect(passkeys.item(device)).toContainText('Sin usar todavía');
        await expect(passkeys.empty).toBeHidden();
        // Existe en el autenticador, no sólo en la pantalla...
        expect(await authenticator.credentials()).toHaveLength(1);

        await passkeys.logOut();
        await login.passkey.click();

        await expect(page).toHaveURL(/\/dashboard$/);
        await expect(page.getByText(`Hola, ${name}`)).toBeVisible();

        await passkeys.goto();
        await expect(passkeys.item(device)).toContainText('Último uso');
    });

    test('una passkey eliminada deja de servir para entrar', async ({ page, harness, errors }) => {
        const { email } = await harness.createUser();
        await addVirtualAuthenticator(page);
        const passkeys = new PasskeysPage(page);
        const login = new LoginPage(page);
        const device = uniqueName('Llave');

        await harness.loginAs(email);
        await passkeys.goto();
        await passkeys.register(device);
        await passkeys.remove(device);

        await expect(passkeys.toast('Passkey eliminada.')).toBeVisible();
        await expect(passkeys.empty).toBeVisible();

        await passkeys.logOut();
        errors.allow(/42\d.*\/passkeys\/login/);
        await login.passkey.click();
        await expect(page.getByRole('main').getByRole('alert')).toBeVisible();
        await expect(page).toHaveURL(/\/login$/);
    });

    test('sin superar la huella o el PIN no se registra nada', async ({ page, harness }) => {
        const { email } = await harness.createUser();
        const authenticator = await addVirtualAuthenticator(page);
        await authenticator.rejectUser();
        const passkeys = new PasskeysPage(page);

        await harness.loginAs(email);
        await passkeys.goto();
        await passkeys.register(uniqueName('Rechazada'));

        await expect(page.getByRole('main').getByRole('alert')).toBeVisible();
        await expect(passkeys.empty).toBeVisible();
    });
});

test.describe('Confirmar la contraseña', () => {
    test.use({ role: 'member' });

    test('una contraseña incorrecta no abre la pantalla protegida', async ({ page }) => {
        await page.goto('/user/passkeys');
        await expect(page).toHaveURL(/\/user\/confirm-password$/);

        await confirmPassword(page, 'incorrecta');
        await expectFieldError(page, 'Contraseña');

        await confirmPassword(page);
        await expect(page).toHaveURL(/\/user\/passkeys$/);
    });
});
