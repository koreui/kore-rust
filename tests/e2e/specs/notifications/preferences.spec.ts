import { expect, test } from '../../fixtures';
import { NotificationsPage, PreferencesPage } from '../../pages/notifications';
import { uniqueName } from '../../support/data';

test.describe('Notificaciones · preferencias', () => {
    test('apagar un canal se conserva y no toca los demás', async ({ page, harness }) => {
        const { email } = await harness.createUser();
        const preferences = new PreferencesPage(page);
        const mail = preferences.channel('Cuenta', 'Correo');

        await harness.loginAs(email);
        await preferences.goto();
        await expect(mail).toBeChecked();
        await preferences.toggle('Cuenta', 'Correo');
        await expect(mail).not.toBeChecked();
        await preferences.save();
        await expect(preferences.toast('Guardamos tus preferencias.')).toBeVisible();

        await page.reload();
        await expect(mail).not.toBeChecked();
        await expect(preferences.channel('Cuenta', 'En la bandeja')).toBeChecked();
        await expect(preferences.channel('Sistema', 'Correo')).toBeChecked();
    });

    test('con la bandeja apagada, los avisos de esa categoría no llegan', async ({ page, harness }) => {
        const { email } = await harness.createUser();
        const preferences = new PreferencesPage(page);
        const [muted, kept] = [uniqueName('Silenciado'), uniqueName('Recibido')];

        await harness.loginAs(email);
        await preferences.goto();
        await preferences.toggle('Actividad', 'En la bandeja');
        await expect(preferences.channel('Actividad', 'En la bandeja')).not.toBeChecked();
        await preferences.save();
        await expect(preferences.toast('Guardamos tus preferencias.')).toBeVisible();

        await harness.notify({ email, title: muted, category: 'activity' });
        await harness.notify({ email, title: kept, category: 'account' });

        const inbox = new NotificationsPage(page);
        await inbox.goto();
        await expect(inbox.item(kept)).toBeVisible();
        await expect(inbox.item(muted)).toHaveCount(0);
    });

    test('cada categoría tiene su bloque, sin push mientras no haya dispositivos', async ({ page, harness }) => {
        const { email } = await harness.createUser();
        const preferences = new PreferencesPage(page);

        await harness.loginAs(email);
        await preferences.goto();

        for (const category of ['Sistema', 'Cuenta', 'Actividad']) {
            await expect(preferences.channel(category, 'En la bandeja')).toBeVisible();
            await expect(preferences.channel(category, 'Push')).toHaveCount(0);
        }
        await expect(page.getByText('Canales disponibles')).toBeVisible();
    });
});
