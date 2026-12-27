import { router } from '@inertiajs/react';
import { Passkeys as Client, ServerError } from '@laravel/passkeys';
import { useState, type SubmitEvent } from 'react';
import { Alert } from '@/components/alert';
import { Badge } from '@/components/badge';
import { Button } from '@/components/button';
import { Card } from '@/components/card';
import { ConfirmDialog } from '@/components/confirm-dialog';
import { EmptyState } from '@/components/empty-state';
import { TextField } from '@/components/field';
import { AppLayout } from '@/layouts/app-layout';
import { useDateTime } from '@/lib/dates';
import { usePasskeyError } from '@/lib/passkeys';
import { useT } from '@/lib/t';

interface Passkey {
    id: number;
    name: string;
    authenticator: string | null;
    created_at: string;
    last_used_at: string | null;
}

export default function Passkeys({ passkeys }: { passkeys: Passkey[] }) {
    const t = useT();
    const dateTime = useDateTime();
    const describe = usePasskeyError();
    const [name, setName] = useState('');
    const [busy, setBusy] = useState(false);
    const [error, setError] = useState<string | null>(null);
    const [deleting, setDeleting] = useState<Passkey | null>(null);

    async function register(event: SubmitEvent) {
        event.preventDefault();
        setBusy(true);
        setError(null);

        try {
            await Client.register({ name });
            setName('');
            router.reload();
        } catch (reason) {
            // La confirmación de contraseña caducó con la pantalla abierta: recargar la vuelve a pedir.
            if (reason instanceof ServerError && reason.status === 423) {
                router.visit('/user/passkeys');
            } else {
                setError(describe(reason));
            }
        } finally {
            setBusy(false);
        }
    }

    return (
        <AppLayout title={t('Passkeys')}>
            <Card
                title={t('Añadir una passkey')}
                description={t(
                    'Una passkey te deja entrar con la huella, la cara o el PIN del dispositivo, sin escribir la contraseña.',
                )}
            >
                {error && <Alert type="danger">{error}</Alert>}
                <form
                    onSubmit={(event) => void register(event)}
                    className="grid max-w-xl items-end gap-4 sm:grid-cols-[1fr_auto]"
                >
                    <TextField
                        label={t('Nombre del dispositivo')}
                        placeholder={t('MacBook del trabajo')}
                        value={name}
                        onChange={(event) => setName(event.target.value)}
                        maxLength={255}
                        required
                    />
                    <Button type="submit" disabled={busy}>
                        {t('Registrar passkey')}
                    </Button>
                </form>
            </Card>

            {passkeys.length === 0 ? (
                <EmptyState title={t('Todavía no tienes passkeys')}>
                    {t('Registra una para poder entrar sin contraseña desde este dispositivo.')}
                </EmptyState>
            ) : (
                <Card title={t('Tus passkeys')}>
                    <ul className="divide-y divide-line">
                        {passkeys.map((passkey) => (
                            <li key={passkey.id} className="flex flex-wrap items-center justify-between gap-3 py-3">
                                <div className="min-w-0">
                                    <p className="flex flex-wrap items-center gap-2 font-medium">
                                        <span className="truncate">{passkey.name}</span>
                                        {passkey.authenticator && <Badge>{passkey.authenticator}</Badge>}
                                    </p>
                                    <p className="text-sm text-muted">
                                        {t('Registrada el :date', { date: dateTime(passkey.created_at) })}
                                        {' · '}
                                        {passkey.last_used_at
                                            ? t('Último uso el :date', { date: dateTime(passkey.last_used_at) })
                                            : t('Sin usar todavía')}
                                    </p>
                                </div>
                                <Button
                                    variant="danger"
                                    aria-label={t('Eliminar :name', { name: passkey.name })}
                                    onClick={() => setDeleting(passkey)}
                                >
                                    {t('Eliminar')}
                                </Button>
                            </li>
                        ))}
                    </ul>
                </Card>
            )}

            <ConfirmDialog
                open={deleting !== null}
                title={t('¿Eliminar la passkey «:name»?', { name: deleting?.name ?? '' })}
                description={t('El dispositivo dejará de servir para entrar.')}
                confirmLabel={t('Eliminar')}
                onConfirm={() => deleting && router.delete(`/user/passkeys/${deleting.id}`, { preserveScroll: true })}
                onClose={() => setDeleting(null)}
            />
        </AppLayout>
    );
}
