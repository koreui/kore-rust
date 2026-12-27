import { Form, Link } from '@inertiajs/react';
import { Button } from '@/components/button';
import { PasswordField, TextField } from '@/components/field';
import { AuthLayout } from '@/layouts/auth-layout';
import { useT } from '@/lib/t';

export default function Register({ invitations }: { invitations: boolean }) {
    const t = useT();

    return (
        <AuthLayout
            title={t('Crear cuenta')}
            footer={
                <>
                    {t('¿Ya tienes cuenta?')}{' '}
                    <Link href="/login" className="underline">
                        {t('Inicia sesión')}
                    </Link>
                </>
            }
        >
            <Form
                action="/register"
                method="post"
                resetOnError={['password', 'password_confirmation']}
                className="grid gap-4"
            >
                {({ errors, processing }) => (
                    <>
                        <TextField
                            label={t('Nombre completo')}
                            name="name"
                            autoComplete="name"
                            required
                            error={errors.name}
                        />
                        <TextField
                            label={t('Correo electrónico')}
                            name="email"
                            type="email"
                            autoComplete="username"
                            required
                            error={errors.email}
                        />
                        <PasswordField
                            label={t('Contraseña')}
                            name="password"
                            autoComplete="new-password"
                            required
                            hint={t('Al menos 10 caracteres, con letras y números.')}
                            error={errors.password}
                        />
                        <PasswordField
                            label={t('Confirmar contraseña')}
                            name="password_confirmation"
                            autoComplete="new-password"
                            required
                        />
                        {invitations && (
                            <TextField
                                label={t('Código de invitación')}
                                name="invitation_code"
                                autoComplete="off"
                                autoCapitalize="characters"
                                required
                                hint={t('Te lo dio quien te invitó.')}
                                error={errors.invitation_code}
                            />
                        )}
                        <Button type="submit" disabled={processing}>
                            {t('Crear cuenta')}
                        </Button>
                    </>
                )}
            </Form>
        </AuthLayout>
    );
}
