import { expect, type Page } from '@playwright/test';

/** Lo que comparten las pantallas con sesión: el marco, los avisos y los diálogos. */
export class App {
    constructor(protected readonly page: Page) {}

    title(name: string | RegExp) {
        return this.page.getByRole('heading', { level: 1, name });
    }

    get navigation() {
        return this.page.getByRole('navigation', { name: 'Navegación' });
    }

    menuItem(name: string) {
        return this.navigation.getByRole('link', { name, exact: true });
    }

    /** Un aviso de `KoreToaster`. El texto sale también en la región que oye el lector de pantalla. */
    toast(text: string) {
        return this.page.getByRole('region', { name: 'Notificaciones' }).getByText(text).first();
    }

    get bell() {
        return this.page.getByRole('banner').getByRole('button', { name: /^Notificaciones/ });
    }

    dialog(title: string | RegExp) {
        return this.page.getByRole('dialog', { name: title });
    }

    /** La pregunta de `KoreConfirm`. */
    confirmation(title: string | RegExp) {
        return this.page.getByRole('alertdialog', { name: title });
    }

    row(text: string) {
        return this.page.getByRole('row').filter({ hasText: text });
    }

    get rows() {
        return this.page.locator('tbody').getByRole('row');
    }

    /** Elige una acción del menú de una fila. */
    async rowAction(text: string, action: string) {
        await this.row(text).getByRole('button', { name: 'Acciones' }).click();
        await this.page.getByRole('menuitem', { name: action, exact: true }).click();
    }

    /** El pie de las tablas: «Mostrando 1 a 25 de 26 resultados». */
    results(from: number, to: number, total: number) {
        return this.page.getByText(`Mostrando ${from} a ${to} de ${total} resultados`);
    }

    get pageSize() {
        return this.page.getByLabel('Por página');
    }

    async goToPage(number: number) {
        await this.page.getByLabel(`Ir a la página ${number}`, { exact: true }).click();
    }

    header(name: string) {
        return this.page.getByRole('columnheader').filter({ hasText: name });
    }

    async sortBy(name: string) {
        await this.page.getByRole('button', { name: `Ordenar por ${name}` }).click();
    }

    async toggleColumn(name: string) {
        const menu = this.page.getByRole('menu', { name: 'Columnas' });

        await this.page.getByRole('button', { name: 'Columnas', exact: true }).click();
        await menu.getByRole('menuitemcheckbox', { name, exact: true }).click();
        await this.page.keyboard.press('Escape');
        await expect(menu).toBeHidden();
    }

    async search(text: string) {
        await this.page.getByRole('searchbox').fill(text);
        await expect(this.page).toHaveURL((url) => (url.searchParams.get('q') ?? '') === text);
    }

    /** Elige una opción de un `KoreSelect`, esté en un formulario o en los filtros. */
    async choose(label: string, option: string) {
        await this.page.getByRole('combobox', { name: label }).click();
        await this.page.getByRole('option', { name: option, exact: true }).click();
    }

    async filterBy(label: string, option: string) {
        await this.page.getByRole('button', { name: /^Filtros/ }).click();
        await this.choose(label, option);
        await this.page.keyboard.press('Escape');
    }

    async logOut() {
        await this.page.getByRole('button', { name: 'Cerrar sesión' }).click();
        await expect(this.page).toHaveURL(/\/login$/);
    }
}

/** Un campo por su etiqueta entera. El asterisco de los obligatorios forma parte de ella. */
export function fieldByLabel(page: Page, label: string) {
    return page.getByLabel(new RegExp(`^\\s*${label}(\\s*\\*)?\\s*$`));
}

/** El mensaje que un campo lleva debajo, sea error o ayuda. */
export async function expectFieldError(page: Page, label: string, message?: string | RegExp) {
    const field = fieldByLabel(page, label);

    await expect(field).toHaveAttribute('aria-invalid', 'true');

    if (message) {
        await expect(field).toHaveAccessibleDescription(message);
    }
}
