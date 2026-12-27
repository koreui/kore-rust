import type { Page } from '@playwright/test';
import { DEFAULT_PASSWORD, SEEDED_INVITATION_CODE } from '../support/users';
import { App } from './app';

interface Registration {
    name: string;
    email: string;
    password: string;
    confirmation?: string;
    invitationCode?: string;
}

export class LoginPage extends App {
    readonly heading = this.title('Iniciar sesión');
    readonly submit = this.page.getByRole('button', { name: 'Entrar', exact: true });
    readonly passkey = this.page.getByRole('button', { name: 'Entrar con passkey' });

    async goto() {
        await this.page.goto('/login');
    }

    async login(email: string, password: string) {
        await this.page.getByLabel('Correo electrónico').fill(email);
        await this.page.getByLabel('Contraseña', { exact: true }).fill(password);
        await this.submit.click();
    }
}

export class RegisterPage extends App {
    async goto() {
        await this.page.goto('/register');
    }

    async register({
        name,
        email,
        password,
        confirmation = password,
        invitationCode = SEEDED_INVITATION_CODE,
    }: Registration) {
        await this.page.getByLabel('Nombre completo').fill(name);
        await this.page.getByLabel('Correo electrónico').fill(email);
        await this.page.getByLabel('Contraseña', { exact: true }).fill(password);
        await this.page.getByLabel('Confirmar contraseña').fill(confirmation);
        await this.page.getByLabel('Código de invitación').fill(invitationCode);
        await this.page.getByRole('button', { name: 'Crear cuenta' }).click();
    }
}

export class MagicLinkPage extends App {
    readonly code = this.page.getByLabel('Código', { exact: true });
    readonly sendCode = this.page.getByRole('button', { name: 'Enviar código' });

    async goto() {
        await this.page.goto('/magic-link');
    }

    async requestCode(email: string) {
        await this.page.getByLabel('Correo electrónico').fill(email);
        await this.sendCode.click();
    }

    async submitCode(code: string) {
        await this.code.fill(code);
        await this.page.getByRole('button', { name: 'Verificar y entrar' }).click();
    }
}

/** Las pantallas que piden la contraseña antes de abrirse pasan por aquí. */
export async function confirmPassword(page: Page, password = DEFAULT_PASSWORD) {
    await page.getByLabel('Contraseña', { exact: true }).fill(password);
    await page.getByRole('button', { name: 'Confirmar', exact: true }).click();
}

export class PasskeysPage extends App {
    readonly heading = this.title('Passkeys');
    readonly empty = this.page.getByText('Todavía no tienes passkeys');

    async goto(password?: string) {
        await this.page.goto('/user/passkeys');
        await confirmPassword(this.page, password);
    }

    async register(device: string) {
        await this.page.getByLabel('Nombre del dispositivo').fill(device);
        await this.page.getByRole('button', { name: 'Registrar passkey' }).click();
    }

    item(device: string) {
        return this.page.getByRole('listitem').filter({ hasText: device });
    }

    async remove(device: string) {
        await this.page.getByRole('button', { name: `Eliminar ${device}` }).click();
        await this.dialog(`¿Eliminar la passkey «${device}»?`).getByRole('button', { name: 'Eliminar' }).click();
    }
}

export class TwoFactorPage extends App {
    readonly code = this.page.getByLabel('Código', { exact: true });
    readonly recoveryCodes = this.page.getByRole('main').getByRole('listitem');

    async goto() {
        await this.page.goto('/user/two-factor-authentication');
        await confirmPassword(this.page);
    }

    /** Empieza la activación y devuelve la clave del autenticador. */
    async start() {
        await this.page.getByRole('button', { name: 'Activar' }).click();

        return (await this.page.locator('code').textContent()) ?? '';
    }

    async confirm(code: string) {
        await this.code.fill(code);
        await this.page.getByRole('button', { name: 'Confirmar', exact: true }).click();
    }

    /** El reto que aparece al entrar. */
    async answer(code: string) {
        await this.code.fill(code);
        await this.page.getByRole('button', { name: 'Continuar' }).click();
    }
}

export class InvitationsPage extends App {
    readonly heading = this.title('Invitaciones');

    async goto() {
        await this.page.goto('/invitations');
    }

    /** Crea un código y lo devuelve. */
    async create({ note, maxUses, role }: { note: string; maxUses?: number; role?: string }) {
        await this.page.goto('/invitations/create');

        if (role) {
            await this.page.getByLabel('Rol de quien se registre').selectOption({ label: role });
        }

        if (maxUses) {
            await this.page.getByLabel('Límite de registros').fill(String(maxUses));
        }

        await this.page.getByLabel('Nota').fill(note);
        await this.page.getByRole('button', { name: 'Crear invitación' }).click();

        return (await this.page.locator('code').textContent()) ?? '';
    }

    async revoke(code: string) {
        await this.page.getByRole('button', { name: `Revocar ${code}` }).click();
        await this.dialog(`¿Revocar el código ${code}?`).getByRole('button', { name: 'Revocar' }).click();
    }
}
