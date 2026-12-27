import { Head, Link, usePage } from '@inertiajs/react';
import { LogOut, Menu, PanelLeft } from 'lucide-react';
import { type ReactNode, useState } from 'react';
import { Avatar } from '@/components/avatar';
import { NotificationBell } from '@/components/notification-bell';
import { Spotlight } from '@/components/spotlight';
import { ThemeSwitch } from '@/components/theme-switch';
import { Toast } from '@/components/toast';
import { navigation } from '@/lib/navigation';
import { useT } from '@/lib/t';
import { useCan } from '@/lib/use-can';

interface Props {
    title: string;
    actions?: ReactNode;
    children: ReactNode;
}

const iconButton =
    'inline-flex size-10 shrink-0 cursor-pointer items-center justify-center rounded-md text-muted hover:bg-line hover:text-ink';

export function AppLayout({ title, actions, children }: Props) {
    const { props, url } = usePage();
    const t = useT();
    const can = useCan();
    const [open, setOpen] = useState(false);
    const [collapsed, setCollapsed] = useState(
        () => typeof localStorage !== 'undefined' && localStorage.getItem('sidebar') === 'collapsed',
    );

    const items = navigation.filter(
        ({ permission, toggle, superadmin }) =>
            (!permission || can(permission)) &&
            (!toggle || props.toggles[toggle]) &&
            (!superadmin || props.auth?.superadmin),
    );
    const groups = [...new Set(items.map(({ group }) => group))];

    function toggleSidebar() {
        localStorage.setItem('sidebar', collapsed ? 'expanded' : 'collapsed');
        setCollapsed(!collapsed);
    }

    return (
        <div className="lg:flex">
            <Head title={`${title} · ${props.name}`} />

            <a
                href="#contenido"
                className="sr-only focus:not-sr-only focus:fixed focus:top-2 focus:left-2 focus:z-50 focus:rounded-md focus:bg-surface focus:px-4 focus:py-2"
            >
                {t('Saltar al contenido')}
            </a>

            {open && (
                <button
                    type="button"
                    aria-label={t('Cerrar menú')}
                    onClick={() => setOpen(false)}
                    className="fixed inset-0 z-30 bg-black/50 lg:hidden"
                />
            )}

            <aside
                className={`fixed inset-y-0 left-0 z-40 flex w-64 flex-col gap-4 border-r border-line bg-surface p-3 lg:sticky lg:top-0 lg:visible lg:h-screen lg:translate-x-0 ${open ? '' : 'invisible -translate-x-full'} ${collapsed ? 'lg:w-17' : ''}`}
            >
                <Link href="/dashboard" className="flex min-h-10 items-center gap-3 px-1.5 font-semibold">
                    <span className="inline-flex size-8 shrink-0 items-center justify-center rounded-md bg-accent text-sm text-on-accent">
                        {props.name.charAt(0).toUpperCase()}
                    </span>
                    <span className={`truncate ${collapsed ? 'lg:sr-only' : ''}`}>{props.name}</span>
                </Link>

                <nav aria-label={t('Principal')} className="grid flex-1 content-start gap-4 overflow-y-auto">
                    {groups.map((group) => (
                        <div key={group} className="grid gap-0.5">
                            <p className={`px-3 pb-1 text-xs text-muted ${collapsed ? 'lg:sr-only' : ''}`}>
                                {t(group)}
                            </p>
                            {items
                                .filter((item) => item.group === group)
                                .map(({ href, label, icon: Icon }) => {
                                    const current =
                                        url === href || url.startsWith(`${href}/`) || url.startsWith(`${href}?`);

                                    return (
                                        <Link
                                            key={href}
                                            href={href}
                                            title={collapsed ? t(label) : undefined}
                                            aria-current={current ? 'page' : undefined}
                                            className="flex min-h-10 items-center gap-3 rounded-md px-3 text-sm text-muted hover:bg-line hover:text-ink aria-[current=page]:bg-line aria-[current=page]:font-medium aria-[current=page]:text-ink"
                                        >
                                            <Icon aria-hidden className="size-4 shrink-0" />
                                            <span className={`truncate ${collapsed ? 'lg:sr-only' : ''}`}>
                                                {t(label)}
                                            </span>
                                        </Link>
                                    );
                                })}
                        </div>
                    ))}
                </nav>

                {props.auth && (
                    <div className="grid gap-2 border-t border-line pt-3">
                        <div className={`flex items-center gap-3 px-1 ${collapsed ? 'lg:hidden' : ''}`}>
                            <Avatar name={props.auth.name} />
                            <div className="min-w-0 text-sm leading-tight">
                                <p className="truncate font-medium">{props.auth.name}</p>
                                <p className="truncate text-xs text-muted">{props.auth.email}</p>
                            </div>
                        </div>
                        <div className="flex items-center justify-between">
                            <div className={collapsed ? 'lg:hidden' : ''}>
                                <ThemeSwitch />
                            </div>
                            <Link
                                href="/logout"
                                method="post"
                                as="button"
                                aria-label={t('Cerrar sesión')}
                                title={t('Cerrar sesión')}
                                className={iconButton}
                            >
                                <LogOut aria-hidden className="size-4" />
                            </Link>
                        </div>
                    </div>
                )}
            </aside>

            <div className="min-w-0 flex-1">
                <header className="sticky top-0 z-20 flex items-center gap-2 border-b border-line bg-canvas px-4 py-2">
                    <button
                        type="button"
                        aria-label={t('Abrir menú')}
                        onClick={() => setOpen(true)}
                        className={`${iconButton} lg:hidden`}
                    >
                        <Menu aria-hidden className="size-5" />
                    </button>
                    <button
                        type="button"
                        aria-label={t('Contraer menú')}
                        aria-pressed={collapsed}
                        onClick={toggleSidebar}
                        className={`${iconButton} hidden lg:inline-flex`}
                    >
                        <PanelLeft aria-hidden className="size-4" />
                    </button>
                    <Spotlight items={items} />
                    <div className="ml-auto flex items-center gap-2">
                        {props.bell && <NotificationBell bell={props.bell} />}
                    </div>
                </header>

                <main id="contenido" tabIndex={-1} className="mx-auto grid max-w-6xl gap-6 p-4 outline-none md:p-8">
                    <div className="flex flex-wrap items-center justify-between gap-3">
                        <h1 className="text-2xl font-semibold text-balance">{title}</h1>
                        {actions}
                    </div>
                    {children}
                </main>
            </div>

            <Toast />
        </div>
    );
}
