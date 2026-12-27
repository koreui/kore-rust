import { Form } from '@inertiajs/react';
import { Button } from '@/components/button';
import { PasswordField, TextField } from '@/components/field';
import { AuthLayout } from '@/layouts/auth-layout';
import { useT } from '@/lib/t';

export default function ResetPassword({ token, email }: { token: string; email: string }) {
    const t = useT();

    return (
        <AuthLayout title={t('Restablecer contraseña')}>
            <Form
                action="/reset-password"
                method="post"
                resetOnError={['password', 'password_confirmation']}
                className="grid gap-4"
            >
                {({ errors, processing }) => (
                    <>
                        <input type="hidden" name="token" value={token} />
                        <TextField
                            label={t('Correo electrónico')}
                            name="email"
                            type="email"
                            autoComplete="username"
                            defaultValue={email}
                            readOnly
                            error={errors.email}
                        />
                        <PasswordField
                            label={t('Nueva contraseña')}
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
                        <Button type="submit" disabled={processing}>
                            {t('Restablecer contraseña')}
                        </Button>
                    </>
                )}
            </Form>
        </AuthLayout>
    );
}
