import { fileURLToPath } from 'node:url';
import { expect } from '../fixtures';
import { fieldByLabel } from '../pages/app';
import { LoginPage } from '../pages/auth';
import { UserFormPage, UsersPage } from '../pages/users';
import { STRONG_PASSWORD } from '../support/data';
import { DEFAULT_PASSWORD, SEEDED_USERS } from '../support/users';
import { guide } from './guide';

const PHOTO = fileURLToPath(new URL('../fixtures/files/avatar.png', import.meta.url));

guide(
    {
        slug: '01-usuarios',
        title: 'Gestionar usuarios',
        audience: 'Para quien administra las cuentas: dar de alta, corregir, suspender y encontrar personas.',
        introduction:
            'Cada persona entra con su propia cuenta, y el rol de esa cuenta decide qué puede hacer. Si al entrar no ves «Usuarios» en el menú, tu cuenta no tiene permiso: pídeselo a quien administre el sistema.',
    },
    async ({ page, harness, guide }) => {
        const login = new LoginPage(page);
        const users = new UsersPage(page);
        const form = new UserFormPage(page);
        const email = 'ana.beltran@example.test';

        // La guía se puede repetir sin volver a sembrar...
        await harness.deleteUser(email);

        guide.chapter('Entrar', 'Hace falta el correo y la contraseña que te dio quien administra el sistema.');

        await guide.step(
            'Abre la aplicación',
            'Escribe tu correo y tu contraseña. Marca **Mantener sesión iniciada** sólo si el equipo es tuyo.',
            async () => {
                await login.goto();
                await page.getByLabel('Correo electrónico').fill(SEEDED_USERS.superadmin.email);
                await fieldByLabel(page, 'Contraseña').fill(DEFAULT_PASSWORD);
            },
        );
        await guide.press(
            'Pulsa «Entrar»',
            'Si algo no coincide, el aviso no dice cuál de los dos datos falla: es por seguridad.',
            login.submit,
        );
        await guide.step(
            'Ya estás dentro',
            'A la izquierda está el menú y, debajo, tu nombre, el tema y el botón para cerrar sesión.',
            () => expect(users.title('Dashboard')).toBeVisible(),
        );

        guide.chapter('El listado', 'Quién tiene cuenta, con qué correo y desde cuándo.');

        await guide.press('Abre «Usuarios»', 'Está en el menú, en el grupo **Gestión**.', users.menuItem('Usuarios'));
        await guide.step(
            'Esto es el listado',
            'Hay una fila por persona, con las más recientes arriba. Pulsa el título de una columna para ordenar por ella, y **Columnas** para ocultar las que no uses.',
            () => expect(users.heading).toBeVisible(),
            { note: 'Los superadministradores no aparecen: no se gestionan desde esta pantalla.' },
        );

        guide.chapter('Dar de alta a una persona', 'Su nombre, el correo con el que entrará y lo que podrá hacer.');

        await guide.press('Pulsa «Nuevo usuario»', 'Está arriba a la derecha.', users.create);
        await guide.step(
            'Rellena sus datos',
            'El correo no puede repetirse. La contraseña es la inicial: la persona puede cambiarla desde su perfil.',
            async () => {
                await expect(form.title('Nuevo usuario')).toBeVisible();
                await form.fill({ name: 'Ana Beltrán', email, password: STRONG_PASSWORD, role: 'Usuario' });
            },
        );
        await guide.step(
            'Decide qué puede hacer',
            'El rol ya trae sus permisos. Debajo puedes sumar otros sólo para esta persona: aquí, ver el listado de usuarios.',
            () => form.permission('Ver usuarios').check(),
            { fullPage: true, note: 'Nadie puede conceder un permiso que no tiene.' },
        );
        await guide.press(
            'Guarda',
            'La cuenta queda lista para entrar.',
            page.getByRole('button', { name: 'Guardar', exact: true }),
        );
        await guide.step('Ya sale en el listado', 'Un aviso confirma el alta.', async () => {
            await expect(users.toast('Usuario creado.')).toBeVisible();
            await expect(users.row(email)).toBeVisible();
        });

        guide.chapter('Encontrarla y corregir sus datos', 'Un apellido que faltaba o un correo mal escrito.');

        await guide.step(
            'Búscala',
            'Escribe parte de su nombre o de su correo: la tabla se filtra sola. En **Filtros** puedes elegir también el rol.',
            async () => {
                await users.find('ana.beltran');
                await expect(users.rows).toHaveCount(1);
            },
        );
        await guide.press(
            'Abre las acciones de su fila',
            'Es el botón de los tres puntos, al final.',
            users.row(email).getByRole('button', { name: 'Acciones' }),
        );
        await guide.press('Pulsa «Editar»', 'Se abre su ficha.', users.action('Editar'));
        await guide.step(
            'Cambia lo que haga falta',
            'Deja la contraseña vacía para conservar la que tiene.',
            async () => {
                await expect(form.title('Editar usuario')).toBeVisible();
                await form.fill({ name: 'Ana Beltrán Ruiz' });
            },
            { fullPage: true, note: 'Si escribes una contraseña nueva, la anterior deja de servir: avísale antes.' },
        );
        await guide.press(
            'Guarda el cambio',
            'Vuelves al listado con el nombre corregido.',
            page.getByRole('button', { name: 'Guardar', exact: true }),
        );

        guide.chapter('Ponerle una foto', 'Se sube desde la ficha de una cuenta que ya existe.');

        await guide.step(
            'Elige la imagen',
            'En su ficha, elige un PNG, JPG o WebP y pulsa **Guardar foto**. La foto se guarda en ese momento, aparte del resto de la ficha.',
            async () => {
                await expect(users.toast('Usuario actualizado.')).toBeVisible();
                await users.find('ana.beltran');
                await users.edit(email);
                await form.uploadPhoto(PHOTO);
                await expect(form.replacePhoto).toBeVisible();
            },
            { note: 'La imagen de esta guía es un color liso de ejemplo.' },
        );
        await guide.step('La foto sale en el listado', 'Al principio de su fila.', async () => {
            await users.goto();
            await users.find('ana.beltran');
            await expect(users.row(email).locator('img')).toBeVisible();
        });

        guide.chapter('Suspender una cuenta', 'Para que alguien deje de entrar sin perder sus datos.');

        await guide.step('Abre su ficha', 'Arriba está el **estado de la cuenta**.', async () => {
            await users.edit(email);
            await expect(form.suspend).toBeVisible();
        });
        await guide.press(
            'Pulsa «Suspender»',
            'Si tenía la aplicación abierta, se cierra en cuanto haga algo.',
            form.suspend,
        );
        await guide.step(
            'La cuenta queda suspendida',
            'No puede entrar hasta que pulses **Activar** en esta misma ficha.',
            async () => {
                await expect(form.status('Suspendida')).toBeVisible();
                await form.activate.scrollIntoViewIfNeeded();
            },
        );
    },
);
