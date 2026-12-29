import { App, fieldByLabel } from './app';

interface UserFields {
    name?: string;
    email?: string;
    password?: string;
    role?: 'Administrador' | 'Usuario';
}

export class UsersPage extends App {
    readonly heading = this.title('Usuarios');
    readonly create = this.page.getByRole('main').getByRole('link', { name: 'Nuevo usuario' });

    async goto() {
        await this.page.goto('/users');
    }

    async find(text: string) {
        await this.search(text);
    }

    async edit(email: string) {
        await this.rowAction(email, 'Editar');
    }

    async askToDelete(email: string) {
        await this.rowAction(email, 'Eliminar');
    }

    async openActions(email: string) {
        await this.row(email).getByRole('button', { name: 'Acciones' }).click();
    }

    /** Una acción del menú de fila que esté abierto. */
    action(name: string) {
        return this.page.getByRole('menuitem', { name, exact: true });
    }

    readonly deletion = this.confirmation('¿Eliminar este usuario?');
}

export class UserFormPage extends App {
    readonly name = fieldByLabel(this.page, 'Nombre');
    readonly email = this.page.getByLabel('Email');
    readonly password = fieldByLabel(this.page, 'Contraseña');
    readonly photo = this.page.locator('input[type=file]').and(this.page.getByLabel('Foto de perfil'));
    readonly replacePhoto = this.page.getByLabel('Sustituir por otro archivo');

    async gotoCreate() {
        await this.page.goto('/users/create');
    }

    async gotoEdit(id: number) {
        await this.page.goto(`/users/${id}/edit`);
    }

    async fill({ name, email, password, role }: UserFields) {
        if (role) {
            await this.page.getByLabel('Rol', { exact: true }).selectOption({ label: role });
        }

        if (name) {
            await this.name.fill(name);
        }

        if (email) {
            await this.email.fill(email);
        }

        if (password) {
            await this.password.fill(password);
            await this.page.getByLabel('Confirmar contraseña').fill(password);
        }
    }

    async save() {
        await this.page.getByRole('button', { name: 'Guardar', exact: true }).click();
    }

    permission(name: string) {
        return this.page.getByRole('checkbox', { name, exact: true });
    }

    async uploadPhoto(path: string) {
        await this.photo.setInputFiles(path);
        await this.page.getByRole('button', { name: 'Guardar foto' }).click();
    }

    /** Quita la foto vigente; pregunta antes. */
    async removePhoto() {
        await this.page.getByRole('button', { name: /^Quitar archivo/ }).click();
        await this.confirmation('¿Quitar este archivo?').getByRole('button', { name: 'Quitar' }).click();
    }

    /** El estado que muestra el panel de la cuenta. */
    status(label: 'Activa' | 'Pendiente de activación' | 'Suspendida') {
        return this.page.getByRole('main').getByText(label, { exact: true });
    }

    readonly suspend = this.page.getByRole('button', { name: 'Suspender', exact: true });
    readonly activate = this.page.getByRole('button', { name: 'Activar', exact: true });
}
