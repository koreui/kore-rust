import { Passkeys } from '@laravel/passkeys';
import { useState } from 'react';
import { Alert } from '@/components/alert';
import { Button } from '@/components/button';
import { usePasskeyError } from '@/lib/passkeys';
import { useT } from '@/lib/t';

export function PasskeyLogin() {
    const t = useT();
    const describe = usePasskeyError();
    const [busy, setBusy] = useState(false);
    const [error, setError] = useState<string | null>(null);

    async function signIn() {
        setBusy(true);
        setError(null);

        try {
            const { redirect } = await Passkeys.verify();
            window.location.assign(redirect ?? '/dashboard');
        } catch (reason) {
            setError(describe(reason));
            setBusy(false);
        }
    }

    return (
        <div className="grid gap-2">
            <Button variant="secondary" disabled={busy} onClick={() => void signIn()}>
                {t('Entrar con passkey')}
            </Button>
            {error && <Alert type="danger">{error}</Alert>}
        </div>
    );
}
