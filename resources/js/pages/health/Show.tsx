import { Link } from '@inertiajs/react';
import { Badge } from '@/components/badge';
import { buttonClass } from '@/components/button';
import { EmptyState } from '@/components/empty-state';
import { AppLayout } from '@/layouts/app-layout';
import { useDateTime } from '@/lib/dates';
import { useT } from '@/lib/t';

/** `HealthStatus`, de `kore-health-rust`. */
type HealthStatus = 'ok' | 'warning' | 'failed' | 'crashed';

interface Result {
    check_name: string;
    check_label: string;
    status: HealthStatus;
    short_summary: string;
    notification_message: string;
}

const statuses: Record<HealthStatus, { color: 'success' | 'warning' | 'danger'; label: string }> = {
    ok: { color: 'success', label: 'Correcto' },
    warning: { color: 'warning', label: 'Atención' },
    failed: { color: 'danger', label: 'Falla' },
    crashed: { color: 'danger', label: 'Error' },
};

export default function Show({ results, finished_at }: { results: Result[]; finished_at: string | null }) {
    const t = useT();
    const dateTime = useDateTime();

    return (
        <AppLayout
            title={t('Salud del sistema')}
            actions={
                <Link href="/health?fresh=1" className={buttonClass('secondary')}>
                    {t('Comprobar ahora')}
                </Link>
            }
        >
            {results.length === 0 ? (
                <EmptyState title={t('Todavía no hay resultados')}>{t('Los guarda la agenda cada minuto.')}</EmptyState>
            ) : (
                <>
                    <p className="text-sm text-muted">
                        {t('Última comprobación: :date', { date: dateTime(finished_at) })}
                    </p>
                    <ul className="divide-y divide-line rounded-lg border border-line bg-surface">
                        {results.map((result) => (
                            <li
                                key={result.check_name}
                                className="flex flex-wrap items-center gap-x-4 gap-y-1 px-4 py-3"
                            >
                                <span className="font-medium">{result.check_label}</span>
                                <span className="text-sm text-muted">
                                    {result.notification_message || result.short_summary}
                                </span>
                                <span className="ml-auto">
                                    <Badge color={statuses[result.status].color}>
                                        {t(statuses[result.status].label)}
                                    </Badge>
                                </span>
                            </li>
                        ))}
                    </ul>
                </>
            )}
        </AppLayout>
    );
}
