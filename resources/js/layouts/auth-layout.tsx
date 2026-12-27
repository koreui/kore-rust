import { Head, Link, usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';
import { Alert } from '@/components/alert';
import { ThemeSwitch } from '@/components/theme-switch';

interface Props {
    title: string;
    description?: string;
    footer?: ReactNode;
    children: ReactNode;
}

export function AuthLayout({ title, description, footer, children }: Props) {
    const { name, status } = usePage().props;

    return (
        <>
            <Head title={title} />

            <header className="fixed inset-x-0 top-0 flex items-center justify-between gap-4 bg-canvas px-4 py-3">
                <Link href="/" className="font-semibold">
                    {name}
                </Link>
                <ThemeSwitch />
            </header>

            <main className="mx-auto grid min-h-screen max-w-sm content-center gap-6 px-4 py-20">
                <div className="grid gap-1">
                    <h1 className="text-2xl font-semibold text-balance">{title}</h1>
                    {description && <p className="text-sm text-muted">{description}</p>}
                </div>

                {status && <Alert type="info">{status}</Alert>}

                {children}

                {footer && <div className="text-sm text-muted">{footer}</div>}
            </main>
        </>
    );
}
