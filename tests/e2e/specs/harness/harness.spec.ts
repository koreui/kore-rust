import { expect, test } from '../../fixtures';
import { uniqueEmail } from '../../support/data';

test.describe('Harness', () => {
    test('apunta a un entorno y una base de pruebas', async ({ harness }) => {
        const { environment, database, users } = await harness.ping();

        expect(environment).toBe('e2e');
        expect(database).toMatch(/e2e|test/);
        expect(users).toBeGreaterThanOrEqual(4);
    });

    test('crea una cuenta, entra con ella y la borra', async ({ page, harness }) => {
        const email = uniqueEmail('harness');
        const account = await harness.createUser({ email, permissions: ['users.view'] });

        expect(account).toMatchObject({ email, role: 'Usuario', permissions: ['users.view'] });

        await harness.loginAs(email);
        await page.goto('/users');
        await expect(page.getByRole('heading', { name: 'Usuarios', level: 1 })).toBeVisible();

        await harness.logout();
        await page.goto('/users');
        await expect(page).toHaveURL(/\/login$/);

        expect(await harness.deleteUser(email)).toEqual({ deleted: 1 });
        await expect(harness.loginAs(email)).rejects.toThrow('404');
    });

    test('corre un comando de la aplicación y devuelve su resultado', async ({ harness }) => {
        expect(await harness.command('webhooks:dispatch', ['--help'])).toMatchObject({
            exit_code: 0,
            output: expect.stringContaining('webhooks:dispatch'),
        });
        expect(await harness.command('webhooks:dispatch')).toMatchObject({ exit_code: 0 });
    });
});
