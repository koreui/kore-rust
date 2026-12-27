import { expect, test } from '../../fixtures';
import { expectFieldError } from '../../pages/app';
import { InvitationsPage, RegisterPage } from '../../pages/auth';
import { STRONG_PASSWORD, uniqueEmail, uniqueName } from '../../support/data';

test.describe('Invitaciones', () => {
    test.use({ role: 'superadmin' });

    test('un código recién creado aparece disponible en el listado', async ({ page }) => {
        const invitations = new InvitationsPage(page);
        const note = uniqueName('Campaña');

        const code = await invitations.create({ note, maxUses: 5 });
        expect(code).toMatch(/^[A-Z0-9]{8}$/);
        await expect(invitations.toast('Código de invitación creado.')).toBeVisible();

        await page.getByRole('link', { name: 'Ver todas las invitaciones' }).click();
        await expect(invitations.heading).toBeVisible();

        for (const text of [note, '0 / 5', 'Disponible']) {
            await expect(invitations.row(code)).toContainText(text);
        }
    });

    test('revocar un código lo deja caducado', async ({ page }) => {
        const invitations = new InvitationsPage(page);
        const code = await invitations.create({ note: uniqueName('Para revocar') });

        await invitations.goto();
        await invitations.revoke(code);

        await expect(invitations.toast('El código ya no acepta registros.')).toBeVisible();
        await expect(invitations.row(code)).toContainText('Caducado');
        await expect(invitations.row(code).getByRole('button')).toHaveCount(0);
    });

    test('un visitante se registra con el código, que da su rol y se agota', async ({ page, asGuest }) => {
        const invitations = new InvitationsPage(page);
        const code = await invitations.create({ note: uniqueName('Alta'), maxUses: 1, role: 'Administrador' });
        const register = new RegisterPage(asGuest);
        const email = uniqueEmail('invitado');

        await register.goto();
        await register.register({
            name: uniqueName('Invitado'),
            email,
            password: STRONG_PASSWORD,
            invitationCode: code.toLowerCase(),
        });
        await expect(asGuest).toHaveURL(/\/email\/verify$/);

        await invitations.goto();
        await expect(invitations.row(code)).toContainText('1 / 1');
        await expect(invitations.row(code)).toContainText('Agotado');

        await page.goto(`/users?search=${email}`);
        await expect(invitations.row(email)).toContainText('Administrador');
    });
});

test('un código inventado no deja crear la cuenta', async ({ page }) => {
    const register = new RegisterPage(page);

    await register.goto();
    await register.register({
        name: uniqueName(),
        email: uniqueEmail('sin-invitacion'),
        password: STRONG_PASSWORD,
        invitationCode: 'NOEXISTE',
    });

    await expectFieldError(page, 'Código de invitación');
    await expect(page).toHaveURL(/\/register$/);
});
