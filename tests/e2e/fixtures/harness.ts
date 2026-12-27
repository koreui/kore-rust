import { type APIRequestContext, type APIResponse, expect } from '@playwright/test';
import type { NotificationCategory } from '@/types/generated/NotificationCategory';
import type { Permission } from '@/types/generated/Permission';
import type { Role } from '@/types/generated/Role';

export interface Account {
    id: number;
    email: string;
    role: Role;
    permissions: Permission[];
}

export interface Mail {
    to: string;
    subject: string;
    body: string;
    otp: string | null;
    links: string[];
}

interface NewAccount {
    role?: Role;
    email?: string;
    name?: string;
    password?: string;
    permissions?: Permission[];
}

interface Notice {
    email: string;
    title?: string;
    body?: string;
    category?: NotificationCategory;
    url?: string;
}

/**
 * Cliente de `/__e2e__/*` (`src/modules/e2e`). Lo que un test prueba se hace por la interfaz; lo que da
 * por hecho se monta con esto.
 */
export class Harness {
    /** Con `page.request`, las sesiones que abre son las del navegador. */
    constructor(private readonly api: APIRequestContext) {}

    async ping() {
        const response = await this.api.get('/__e2e__/ping');

        return this.read<{ environment: string; database: string; users: number }>(response);
    }

    async loginAs(email: string) {
        return this.read<Account>(await this.api.post('/__e2e__/login-as', { data: { email } }));
    }

    async logout() {
        await this.read(await this.api.post('/__e2e__/logout'));
    }

    async createUser(account: NewAccount = {}) {
        const response = await this.api.post('/__e2e__/users', { data: { role: 'Usuario', ...account } });

        return this.read<Account>(response);
    }

    async deleteUser(email: string) {
        return this.read<{ deleted: number }>(await this.api.delete('/__e2e__/users', { data: { email } }));
    }

    async notify(notice: Notice) {
        return this.read<{ unread: number }>(await this.api.post('/__e2e__/notify', { data: notice }));
    }

    /** El último correo para esa dirección; espera a que llegue y, si se da, a que tenga ese asunto. */
    async mailTo(email: string, subject?: string): Promise<Mail> {
        let mail: Mail | undefined;

        await expect
            .poll(
                async () => {
                    const response = await this.api.get('/__e2e__/mail/last', { params: { to: email } });
                    mail = response.ok() ? ((await response.json()) as Mail) : undefined;

                    return mail !== undefined && (subject === undefined || mail.subject.includes(subject));
                },
                { message: `Un correo para ${email}${subject ? ` con el asunto «${subject}»` : ''}` },
            )
            .toBe(true);

        return mail as Mail;
    }

    async clearThrottle() {
        await this.read(await this.api.post('/__e2e__/throttle/clear'));
    }

    /** Corre un comando de la aplicación en otro proceso, como haría la agenda. */
    async command(command: 'cache:clear' | 'webhooks:dispatch', args: string[] = []) {
        const response = await this.api.post('/__e2e__/command', { data: { command, arguments: args } });

        return this.read<{ exit_code: number | null; output: string }>(response);
    }

    private async read<T>(response: APIResponse): Promise<T> {
        if (!response.ok()) {
            throw new Error(`El harness respondió ${response.status()} en ${response.url()}: ${await response.text()}`);
        }

        return (await response.json()) as T;
    }
}
