import { App } from './app';

export class NotificationsPage extends App {
    readonly heading = this.title('Notificaciones');
    readonly markAll = this.page.getByRole('main').getByRole('button', { name: 'Marcar todas como leídas' });

    async goto() {
        await this.page.goto('/notifications');
    }

    item(title: string) {
        return this.page.getByRole('main').getByRole('listitem').filter({ hasText: title });
    }

    /** El `input` del interruptor está oculto: se pulsa su texto, como quien lo usa. */
    async toggleUnread() {
        await this.page.getByRole('main').getByText('Sólo sin leer', { exact: true }).click();
    }

    markRead(title: string) {
        return this.item(title).getByRole('button', { name: 'Marcar leída' });
    }
}

export class PreferencesPage extends App {
    readonly heading = this.title('Preferencias de notificación');

    async goto() {
        await this.page.goto('/notifications/preferences');
    }

    channel(category: string, channel: string) {
        return this.page.getByRole('group', { name: category }).getByRole('switch', { name: channel });
    }

    async toggle(category: string, channel: string) {
        await this.page.getByRole('group', { name: category }).getByText(channel, { exact: true }).click();
    }

    async save() {
        await this.page.getByRole('button', { name: 'Guardar preferencias' }).click();
    }
}
