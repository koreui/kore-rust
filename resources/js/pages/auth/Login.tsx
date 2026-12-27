import { Form, Link } from '@inertiajs/react';
import { Button, buttonClass } from '@/components/button';
import { CheckboxField, PasswordField, TextField } from '@/components/field';
import { PasskeyLogin } from '@/components/passkey-login';
import { AuthLayout } from '@/layouts/auth-layout';
import { useT } from '@/lib/t';

const providers = { google: 'Google', github: 'GitHub' };

interface Props {
    magic_links: boolean;
    passkeys: boolean;
    social: (keyof typeof providers)[];
}

export default function Login({ magic_links, passkeys, social }: Props) {
    const t = useT();

    return (
        <AuthLayout
            title={t('Iniciar sesión')}
            footer={
                <>
                    {t('¿No tienes cuenta?')}{' '}
                    <Link href="/register" className="underline">
                        {t('Crear cuenta')}
                    </Link>
                </>
            }
        >
            <Form action="/login" method="post" resetOnError={['password']} className="grid gap-4">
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
                        <PasswordField
                            label={t('Contraseña')}
                            name="password"
                            autoComplete="current-password"
                            required
                            error={errors.password}
                        />
                        <div className="flex flex-wrap items-center justify-between gap-x-4 text-sm">
                            <CheckboxField label={t('Mantener la sesión iniciada')} name="remember" value="true" />
                            <Link href="/forgot-password" className="text-muted underline">
                                {t('¿Olvidaste tu contraseña?')}
                            </Link>
                        </div>
                        <Button type="submit" disabled={processing}>
                            {t('Entrar')}
                        </Button>
                    </>
                )}
            </Form>

            {passkeys && <PasskeyLogin />}

            {magic_links && (
                <Link href="/magic-link" className={buttonClass('secondary')}>
                    {t('Entrar con un código por correo')}
                </Link>
            )}

            {social.map((provider) => (
                <a key={provider} href={`/auth/${provider}/redirect`} className={buttonClass('secondary')}>
                    {t('Entrar con :provider', { provider: providers[provider] })}
                </a>
            ))}
        </AuthLayout>
    );
}
