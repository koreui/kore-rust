import { Head, Link, router } from '@inertiajs/react';
import type { MouseEvent } from 'react';
import { useT } from '@/lib/t';

interface Props {
    document: { path: string; title: string; html: string; headings: { id: string; text: string }[] };
    source_url: string | null;
    /** Sólo en el índice. */
    entries: { path: string; title: string }[] | null;
}

export default function Show({ document, source_url, entries }: Props) {
    const t = useT();

    return (
        <div className="mx-auto grid max-w-6xl grid-cols-1 gap-8 px-4 py-8 lg:grid-cols-[minmax(0,1fr)_16rem]">
            <Head title={document.title} />

            <main className="grid min-w-0 grid-cols-1 content-start gap-6">
                <header className="grid gap-3">
                    <nav aria-label={t('Documentación')} className="flex flex-wrap gap-4 text-sm">
                        {!entries && (
                            <Link href="/docs" className="text-accent hover:underline">
                                {t('Volver al índice')}
                            </Link>
                        )}
                        {source_url && (
                            <a href={source_url} className="text-accent hover:underline">
                                {t('Ver en GitHub')}
                            </a>
                        )}
                    </nav>
                    <h1 className="text-2xl font-semibold">{document.title}</h1>
                </header>

                {/* El servidor ya descartó el HTML crudo y los esquemas peligrosos (modules/docs/markdown.rs). */}
                <article
                    className="docs-prose"
                    onClick={visitInternalLink}
                    dangerouslySetInnerHTML={{ __html: document.html }}
                />

                {entries && (
                    <section className="grid gap-3">
                        <h2 className="text-lg font-semibold">{t('Todos los documentos')}</h2>
                        <ul className="grid gap-2">
                            {entries.map(({ path, title }) => (
                                <li key={path}>
                                    <Link href={`/docs/${path}`} className="text-accent hover:underline">
                                        {title}
                                    </Link>{' '}
                                    <span className="text-sm text-muted">{path}</span>
                                </li>
                            ))}
                        </ul>
                    </section>
                )}
            </main>

            {document.headings.length > 0 && (
                <nav aria-label={t('En esta página')} className="order-first text-sm lg:order-none">
                    <div className="grid gap-2 lg:sticky lg:top-8">
                        <p className="font-medium">{t('En esta página')}</p>
                        <ul className="grid gap-1">
                            {document.headings.map(({ id, text }) => (
                                <li key={id}>
                                    <a href={`#${id}`} className="text-muted hover:text-ink">
                                        {text}
                                    </a>
                                </li>
                            ))}
                        </ul>
                    </div>
                </nav>
            )}
        </div>
    );
}

/** Los enlaces del HTML son `<a>` normales: los que van a otro documento se visitan sin recargar. */
function visitInternalLink(event: MouseEvent<HTMLElement>) {
    const link = event.target instanceof Element ? event.target.closest('a') : null;
    const href = link?.getAttribute('href');

    if (!href?.startsWith('/docs') || event.metaKey || event.ctrlKey || event.shiftKey || event.altKey) {
        return;
    }

    event.preventDefault();
    router.visit(href);
}
