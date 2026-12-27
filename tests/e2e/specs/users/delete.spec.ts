import { expect, test } from '../../fixtures';
import { UsersPage } from '../../pages/users';
import { SEEDED_USERS } from '../../support/users';

test.describe('Usuarios · borrar', () => {
    test.use({ role: 'superadmin' });

    test('pide confirmación: cancelar no borra y confirmar sí', async ({ page, harness }) => {
        const { email } = await harness.createUser();
        const users = new UsersPage(page);

        await users.goto();
        await users.find(email);

        await users.deleteButton(email).click();
        await expect(users.deletion).toContainText(email);
        await users.deletion.getByRole('button', { name: 'Cancelar' }).click();
        await expect(users.deletion).toBeHidden();
        await expect(users.row(email)).toBeVisible();

        await users.deleteButton(email).click();
        await users.deletion.getByRole('button', { name: 'Eliminar' }).click();
        await expect(users.toast('Usuario eliminado.')).toBeVisible();
        await expect(users.row(email)).toHaveCount(0);
    });
});

test.describe('Usuarios · acciones de fila', () => {
    const member = SEEDED_USERS.member.email;

    test.describe('como viewer', () => {
        test.use({ role: 'viewer' });

        test('no hay ninguna', async ({ page }) => {
            const users = new UsersPage(page);

            await users.goto();
            await users.find(member);

            await expect(users.row(member)).toBeVisible();
            await expect(users.row(member).getByRole('link')).toHaveCount(0);
            await expect(users.row(member).getByRole('button')).toHaveCount(0);
        });
    });

    test.describe('como editor', () => {
        test.use({ role: 'editor' });

        test('se puede editar pero no eliminar', async ({ page }) => {
            const users = new UsersPage(page);

            await users.goto();
            await users.find(member);

            await expect(users.row(member).getByRole('link', { name: 'Editar' })).toBeVisible();
            await expect(users.deleteButton(member)).toHaveCount(0);
        });
    });
});
