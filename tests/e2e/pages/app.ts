import { expect, type Page } from '@playwright/test';

/** Lo que comparten las pantallas con sesión: el marco, los avisos y los diálogos. */
export class App {
    constructor(protected readonly page: Page) {}

    title(name: string | RegExp) {
        return this.page.getByRole('heading', { level: 1, name });
    }

    get navigation() {
        return this.page.getByRole('navigation', { name: 'Principal' });
    }

    menuItem(name: string) {
        return this.navigation.getByRole('link', { name, exact: true });
    }

    toast(text: string) {
        return this.page.getByRole('status').filter({ hasText: text });
    }

    get bell() {
        return this.page.getByRole('banner').getByRole('button', { name: /^Notificaciones/ });
    }

    dialog(title: string | RegExp) {
        return this.page.getByRole('dialog', { name: title });
    }

    row(text: string) {
        return this.page.getByRole('row').filter({ hasText: text });
    }

    get rows() {
        return this.page.locator('tbody').getByRole('row');
    }

    /** El pie de las tablas: «Mostrando 1 a 25 de 26 resultados». */
    results(from: number, to: number, total: number) {
        return this.page.getByText(`Mostrando ${from} a ${to} de ${total} resultados`);
    }

    get pageSize() {
        return this.page.getByLabel('Por página');
    }

    async goToPage(number: number) {
        await this.page
            .getByRole('navigation', { name: 'Paginación' })
            .getByRole('link', { name: String(number), exact: true })
            .click();
    }

    header(name: string) {
        return this.page.getByRole('columnheader', { name, exact: true });
    }

    async toggleColumn(name: string) {
        const picker = this.page.getByRole('group').filter({ has: this.page.getByText('Columnas') });
        const column = picker.getByRole('checkbox', { name, exact: true });

        await this.page.locator('summary', { hasText: 'Columnas' }).click();
        await column.click();
        await this.page.locator('summary', { hasText: 'Columnas' }).click();
        await expect(column).toBeHidden();
    }

    async search(label: string, text: string) {
        await this.page.getByLabel(label).fill(text);
        await this.page.getByRole('button', { name: 'Filtrar' }).click();
        // `URLSearchParams` escribe los espacios como hace el formulario...
        await expect(this.page).toHaveURL((url) => url.searchParams.get('search') === text);
    }

    async logOut() {
        await this.page.getByRole('button', { name: 'Cerrar sesión' }).click();
        await expect(this.page).toHaveURL(/\/login$/);
    }
}

/** El mensaje que un campo lleva debajo, sea error o ayuda. */
export async function expectFieldError(page: Page, label: string, message?: string | RegExp) {
    const field = page.getByLabel(label, { exact: true });

    await expect(field).toHaveAttribute('aria-invalid', 'true');

    if (message) {
        await expect(field).toHaveAccessibleDescription(message);
    }
}
