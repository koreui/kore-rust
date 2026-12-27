import { App } from './app';

interface UserFields {
    name?: string;
    email?: string;
    password?: string;
    role?: 'Administrador' | 'Usuario';
}

export class UsersPage extends App {
    readonly heading = this.title('Usuarios');
    readonly create = this.page.getByRole('main').getByRole('link', { name: 'Crear usuario' });

    async goto() {
        await this.page.goto('/users');
    }

    async find(text: string) {
        await this.search('Buscar por nombre o correo', text);
    }

    async edit(email: string) {
        await this.row(email).getByRole('link', { name: 'Editar' }).click();
    }

    deleteButton(email: string) {
        return this.row(email).getByRole('button', { name: /^Eliminar/ });
    }

    readonly deletion = this.dialog('¿Eliminar este usuario?');
}

export class UserFormPage extends App {
    readonly name = this.page.getByLabel('Nombre', { exact: true });
    readonly email = this.page.getByLabel('Correo electrónico');
    readonly password = this.page.getByLabel('Contraseña', { exact: true });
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
            await this.page.getByLabel('Repite la contraseña').fill(password);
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
        await this.page.getByRole('button', { name: 'Guardar archivo' }).click();
    }

    /** El estado que muestra el panel de la cuenta. */
    status(label: 'Activa' | 'Pendiente de activación' | 'Suspendida') {
        return this.page.getByRole('main').getByText(label, { exact: true });
    }

    readonly suspend = this.page.getByRole('button', { name: 'Suspender cuenta' });
    readonly activate = this.page.getByRole('button', { name: 'Activar cuenta' });
}
