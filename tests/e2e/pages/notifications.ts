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
        return this.page.getByRole('group', { name: category }).getByRole('checkbox', { name: channel });
    }

    async save() {
        await this.page.getByRole('button', { name: 'Guardar preferencias' }).click();
    }
}
