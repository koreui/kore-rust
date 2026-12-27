import { Form, Link } from '@inertiajs/react';
import { useState } from 'react';
import { Button } from '@/components/button';
import { TextField } from '@/components/field';
import { AuthLayout } from '@/layouts/auth-layout';
import { useT } from '@/lib/t';

/** `email` llega cuando ya se pidió un código en esta sesión. */
export default function MagicLink({ email }: { email: string | null }) {
    const t = useT();
    const [changing, setChanging] = useState(false);
    const sent = email !== null && !changing;

    return (
        <AuthLayout
            title={t('Entrar con un código')}
            description={
                sent
                    ? t('Si :email tiene una cuenta, le enviamos un código de 6 dígitos. Caduca en 2 minutos.', {
                          email,
                      })
                    : t('Te enviaremos un código a tu correo.')
            }
            footer={
                <Link href="/login" className="underline">
                    {t('Volver al inicio de sesión')}
                </Link>
            }
        >
            {sent ? (
                <Form key="code" action="/magic-link/verify" method="post" resetOnError className="grid gap-4">
                    {({ errors, processing }) => (
                        <>
                            <TextField
                                label={t('Código')}
                                name="code"
                                inputMode="numeric"
                                autoComplete="one-time-code"
                                maxLength={6}
                                autoFocus
                                required
                                error={errors.code}
                            />
                            <Button type="submit" disabled={processing}>
                                {t('Verificar y entrar')}
                            </Button>
                            <Button variant="secondary" onClick={() => setChanging(true)}>
                                {t('Pedir otro código o cambiar el correo')}
                            </Button>
                        </>
                    )}
                </Form>
            ) : (
                <Form
                    key="email"
                    action="/magic-link"
                    method="post"
                    onSuccess={() => setChanging(false)}
                    className="grid gap-4"
                >
                    {({ errors, processing }) => (
                        <>
                            <TextField
                                label={t('Correo electrónico')}
                                name="email"
                                type="email"
                                autoComplete="username"
                                defaultValue={email ?? ''}
                                required
                                error={errors.email}
                            />
                            <Button type="submit" disabled={processing}>
                                {t('Enviar código')}
                            </Button>
                        </>
                    )}
                </Form>
            )}
        </AuthLayout>
    );
}
