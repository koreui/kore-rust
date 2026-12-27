import { Head } from '@inertiajs/react';
import { useT } from '@/lib/t';

export default function Home({ tenant }: { tenant: { id: string; name: string } }) {
    const t = useT();

    return (
        <main className="mx-auto grid max-w-xl gap-2 px-4 py-16">
            <Head title={tenant.name} />
            <h1 className="text-2xl font-semibold">{tenant.name}</h1>
            <p className="text-sm text-muted">
                {t('Identificador')}: <span className="font-mono">{tenant.id}</span>
            </p>
        </main>
    );
}
