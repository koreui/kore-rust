import { expect, test } from '../../fixtures';
import { NotificationsPage } from '../../pages/notifications';
import { uniqueName } from '../../support/data';

test.describe('Notificaciones · bandeja', () => {
    test('un aviso recién llegado se ve, se cuenta y se marca como leído', async ({ page, harness }) => {
        const { email } = await harness.createUser();
        const title = uniqueName('Aviso');
        const inbox = new NotificationsPage(page);

        await harness.notify({ email, title, body: 'Cuerpo del aviso.' });
        await harness.loginAs(email);
        await inbox.goto();

        await expect(inbox.item(title)).toContainText('Cuerpo del aviso.');
        await expect(inbox.bell).toHaveAccessibleName('Notificaciones: 1 sin leer');

        await inbox.markRead(title).click();
        await expect(inbox.markRead(title)).toHaveCount(0);
        await expect(inbox.item(title)).toBeVisible();
        await expect(inbox.bell).toHaveAccessibleName('Notificaciones');
    });

    test('«Marcar todas como leídas» vacía el contador', async ({ page, harness }) => {
        const { email } = await harness.createUser();
        const inbox = new NotificationsPage(page);

        await harness.notify({ email });
        expect((await harness.notify({ email })).unread).toBe(2);
        await harness.loginAs(email);
        await inbox.goto();
        await expect(inbox.bell).toHaveAccessibleName('Notificaciones: 2 sin leer');

        await inbox.markAll.click();

        await expect(inbox.toast('Marcamos tus notificaciones como leídas.')).toBeVisible();
        await expect(inbox.markAll).toHaveCount(0);
        await expect(inbox.bell).toHaveAccessibleName('Notificaciones');
    });

    test('sólo se ve la bandeja propia', async ({ page, harness }) => {
        const mine = await harness.createUser();
        const other = await harness.createUser();
        const [myTitle, otherTitle] = [uniqueName('Mío'), uniqueName('Ajeno')];
        const inbox = new NotificationsPage(page);

        await harness.notify({ email: mine.email, title: myTitle });
        await harness.notify({ email: other.email, title: otherTitle });
        await harness.loginAs(mine.email);
        await inbox.goto();

        await expect(inbox.item(myTitle)).toBeVisible();
        await expect(inbox.item(otherTitle)).toHaveCount(0);
    });

    test('se filtra por categoría y por no leídas', async ({ page, harness }) => {
        const { email } = await harness.createUser();
        const [system, activity] = [uniqueName('Sistema'), uniqueName('Actividad')];
        const inbox = new NotificationsPage(page);

        await harness.notify({ email, title: system });
        await harness.notify({ email, title: activity, category: 'activity' });
        await harness.loginAs(email);
        await inbox.goto();

        await inbox.choose('Categoría', 'Actividad');
        await expect(inbox.item(system)).toHaveCount(0);
        await inbox.markRead(activity).click();
        await expect(inbox.markRead(activity)).toHaveCount(0);

        await inbox.toggleUnread();
        await expect(page.getByRole('switch', { name: 'Sólo sin leer' })).toBeChecked();
        await expect(page.getByText('No hay notificaciones con estos filtros.')).toBeVisible();
    });

    test('la campana enseña lo último y lleva a donde apunta el aviso', async ({ page, harness }) => {
        const { email } = await harness.createUser();
        const title = uniqueName('Con destino');
        const inbox = new NotificationsPage(page);

        await harness.notify({ email, title, url: '/user/profile' });
        await harness.loginAs(email);
        await page.goto('/dashboard');

        await inbox.bell.click();
        await page.getByRole('region', { name: 'Notificaciones' }).getByRole('link', { name: title }).click();

        await expect(page).toHaveURL(/\/user\/profile$/);
    });

    test('se va de la bandeja a las preferencias y se vuelve', async ({ page, harness }) => {
        const { email } = await harness.createUser();
        const inbox = new NotificationsPage(page);

        await harness.loginAs(email);
        await inbox.goto();
        await expect(page.getByText('Todavía no tienes notificaciones.')).toBeVisible();

        await page.getByRole('link', { name: 'Preferencias' }).click();
        await expect(inbox.title('Preferencias de notificación')).toBeVisible();
        await page.getByRole('link', { name: 'Volver a la bandeja' }).click();
        await expect(inbox.heading).toBeVisible();
    });
});
