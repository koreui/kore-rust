import { Link, usePage } from '@inertiajs/react';
import { Layers, ShieldCheck, Users } from 'lucide-react';
import { Card } from '@/components/card';
import { AppLayout } from '@/layouts/app-layout';
import { useT } from '@/lib/t';
import { useCan } from '@/lib/use-can';

const icons = { users: Users, permissions: ShieldCheck, modules: Layers };

interface Stat {
    icon: keyof typeof icons;
    label: string;
    value: number;
}

export default function Dashboard({ stats }: { stats: Stat[] }) {
    const { auth, toggles } = usePage().props;
    const t = useT();
    const can = useCan();

    return (
        <AppLayout title={t('Dashboard')}>
            <p className="text-lg">{t('Hola, :name', { name: auth?.name ?? '' })}</p>

            <dl className="grid gap-4 md:grid-cols-3">
                {stats.map(({ icon, label, value }) => {
                    const Icon = icons[icon];

                    return (
                        <div key={icon} className="grid gap-2 rounded-lg border border-line bg-surface p-5">
                            <dt className="flex items-center justify-between text-sm text-muted">
                                {label}
                                <Icon aria-hidden className="size-4" />
                            </dt>
                            <dd className="text-3xl font-semibold tabular-nums">{value}</dd>
                        </div>
                    );
                })}
            </dl>

            {can('users.view') && (
                <Card
                    title={t('Gestionar usuarios')}
                    description={t('Crear, editar y asignar roles a los usuarios del sistema.')}
                >
                    <Link href="/users" className="justify-self-start text-sm text-accent underline">
                        {t('Ver usuarios')}
                    </Link>
                </Card>
            )}

            {toggles.passkeys && (
                <Card
                    title={t('Passkeys')}
                    description={t('Entra con la huella, la cara o el PIN del dispositivo, sin contraseña.')}
                >
                    <Link href="/user/passkeys" className="justify-self-start text-sm text-accent underline">
                        {t('Gestionar passkeys')}
                    </Link>
                </Card>
            )}

            {toggles.docs && (
                <Card
                    title={t('Documentación')}
                    description={t('Arquitectura, patrón CRUD, autorización y deployment.')}
                >
                    <Link href="/docs" className="justify-self-start text-sm text-accent underline">
                        {t('Ver documentación')}
                    </Link>
                </Card>
            )}
        </AppLayout>
    );
}
