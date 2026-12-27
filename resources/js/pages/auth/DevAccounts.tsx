import { router } from '@inertiajs/react';
import { Alert } from '@/components/alert';
import { Badge } from '@/components/badge';
import { Button } from '@/components/button';
import { Card } from '@/components/card';
import { EmptyState } from '@/components/empty-state';
import { AppLayout } from '@/layouts/app-layout';
import { useT } from '@/lib/t';

interface Account {
    id: number;
    name: string;
    email: string;
    is_current: boolean;
}

export default function DevAccounts({ accounts }: { accounts: Record<string, Account[]> }) {
    const t = useT();
    const groups = Object.entries(accounts);

    return (
        <AppLayout title={t('Cambiar de cuenta')}>
            <Alert type="warning" title={t('Atajo de desarrollo')}>
                {t('Esta pantalla sólo existe con APP_ENV=local. Entrar cambia tu sesión por la de la cuenta elegida.')}
            </Alert>

            {groups.length === 0 && (
                <EmptyState title={t('No hay cuentas de demostración')}>
                    {t('Créalas con `laravel db:seed`.')}
                </EmptyState>
            )}

            {groups.map(([role, items]) => (
                <Card key={role} title={t(role)}>
                    <ul className="divide-y divide-line">
                        {items.map(({ id, name, email, is_current }) => (
                            <li key={id} className="flex flex-wrap items-center justify-between gap-3 py-3">
                                <div className="min-w-0">
                                    <p className="truncate font-medium">{name}</p>
                                    <p className="truncate text-sm text-muted">{email}</p>
                                </div>
                                {is_current ? (
                                    <Badge color="success">{t('Sesión actual')}</Badge>
                                ) : (
                                    <Button
                                        variant="secondary"
                                        aria-label={t('Entrar como :name', { name })}
                                        onClick={() => router.post(`/dev/switch-account/${id}`)}
                                    >
                                        {t('Entrar')}
                                    </Button>
                                )}
                            </li>
                        ))}
                    </ul>
                </Card>
            ))}
        </AppLayout>
    );
}
