import { Form, Link } from '@inertiajs/react';
import { Button } from '@/components/button';
import { TextField } from '@/components/field';
import { AuthLayout } from '@/layouts/auth-layout';
import { useT } from '@/lib/t';

export default function ForgotPassword() {
    const t = useT();

    return (
        <AuthLayout
            title={t('Recuperar contraseña')}
            description={t('Te enviaremos un enlace para elegir una nueva.')}
            footer={
                <Link href="/login" className="underline">
                    {t('Volver al inicio de sesión')}
                </Link>
            }
        >
            <Form action="/forgot-password" method="post" className="grid gap-4">
                {({ errors, processing }) => (
                    <>
                        <TextField
                            label={t('Correo electrónico')}
                            name="email"
                            type="email"
                            autoComplete="username"
                            required
                            error={errors.email}
                        />
                        <Button type="submit" disabled={processing}>
                            {t('Enviar enlace')}
                        </Button>
                    </>
                )}
            </Form>
        </AuthLayout>
    );
}
