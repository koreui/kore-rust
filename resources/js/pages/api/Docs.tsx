import { Head, usePage } from '@inertiajs/react';
import { useEffect, useState } from 'react';
import { Alert } from '@/components/alert';
import { Badge } from '@/components/badge';
import { buttonClass } from '@/components/button';
import { byTag, type Document, type Operation, type Schema, shape, typeName } from '@/lib/openapi';
import { useT } from '@/lib/t';

const SOURCE = '/api/docs.json';

const methodColors = {
    get: 'success',
    post: 'accent',
    put: 'warning',
    patch: 'warning',
    delete: 'danger',
} as const;

export default function Docs() {
    const { name } = usePage().props;
    const t = useT();
    const [document, setDocument] = useState<Document>();
    const [failed, setFailed] = useState(false);

    useEffect(() => {
        fetch(SOURCE)
            .then((response) => (response.ok ? response.json() : Promise.reject(new Error(response.statusText))))
            .then(setDocument)
            .catch(() => setFailed(true));
    }, []);

    return (
        <main className="mx-auto grid max-w-4xl grid-cols-1 gap-8 px-4 py-8">
            <Head title={`API · ${name}`} />

            <header className="flex flex-wrap items-start justify-between gap-3">
                <div className="grid gap-1">
                    <h1 className="text-2xl font-semibold">{document?.info.title ?? 'API'}</h1>
                    <p className="text-sm text-muted">
                        {t('Las peticiones llevan el token en la cabecera Authorization: Bearer.')}
                    </p>
                </div>
                <a href={SOURCE} className={buttonClass('secondary')}>
                    {t('Descargar OpenAPI')}
                </a>
            </header>

            {failed && <Alert type="danger">{t('No se pudo cargar la especificación.')}</Alert>}
            {!document && !failed && <p className="text-muted">{t('Cargando…')}</p>}

            {document &&
                byTag(document).map(([tag, operations]) => (
                    <section key={tag} className="grid grid-cols-1 gap-3">
                        <h2 className="text-lg font-semibold">{tag}</h2>
                        {operations.map((operation) => (
                            <OperationDetails
                                key={`${operation.method} ${operation.path}`}
                                document={document}
                                operation={operation}
                            />
                        ))}
                    </section>
                ))}
        </main>
    );
}

function OperationDetails({ document, operation }: { document: Document; operation: Operation }) {
    const t = useT();
    const { method, path, summary, description, parameters, body, responses, isPublic } = operation;

    return (
        <details className="min-w-0 rounded-lg border border-line bg-surface">
            <summary className="flex min-h-11 cursor-pointer flex-wrap items-center gap-x-3 gap-y-1 px-4 py-2">
                <Badge color={methodColors[method]}>{method.toUpperCase()}</Badge>
                <code className="text-sm break-all">{path}</code>
                <span className="text-sm text-muted">{summary}</span>
            </summary>

            <div className="grid grid-cols-1 gap-5 border-t border-line p-4 text-sm">
                {description && <p>{description}</p>}
                {isPublic && <p className="text-muted">{t('No necesita token.')}</p>}

                {parameters.length > 0 && (
                    <div className="grid gap-2">
                        <h3 className="font-medium">{t('Parámetros')}</h3>
                        <ul className="grid gap-1.5">
                            {parameters.map(({ name, schema = {}, required, description }) => (
                                <Field
                                    key={name}
                                    document={document}
                                    name={name}
                                    schema={schema}
                                    required={required}
                                    description={description}
                                />
                            ))}
                        </ul>
                    </div>
                )}

                {body && (
                    <div className="grid gap-2">
                        <h3 className="font-medium">{t('Cuerpo')}</h3>
                        <Fields document={document} schema={body} />
                    </div>
                )}

                <div className="grid gap-2">
                    <h3 className="font-medium">{t('Respuestas')}</h3>
                    {responses.map(({ status, description, schema }) => (
                        <details key={status}>
                            <summary className="cursor-pointer py-1">
                                <code>{status}</code> <span className="text-muted">{description}</span>
                            </summary>
                            {schema && <Fields document={document} schema={schema} />}
                        </details>
                    ))}
                </div>
            </div>
        </details>
    );
}

interface SchemaProps {
    document: Document;
    schema: Schema;
    /** Los objetos que ya se están pintando: uno que se contiene a sí mismo no se repite. */
    seen?: Schema[];
}

function Fields({ document, schema, seen = [] }: SchemaProps) {
    const object = shape(document, schema);

    if (!object.properties || seen.includes(object)) {
        return null;
    }

    return (
        <ul className="grid gap-1.5 border-l border-line pl-3">
            {Object.entries(object.properties).map(([name, property]) => (
                <Field
                    key={name}
                    document={document}
                    name={name}
                    schema={property}
                    required={object.required?.includes(name)}
                    description={property.description}
                    seen={[...seen, object]}
                />
            ))}
        </ul>
    );
}

function Field({
    document,
    name,
    schema,
    required,
    description,
    seen,
}: SchemaProps & { name: string; required?: boolean; description?: string }) {
    const t = useT();

    return (
        <li className="grid gap-1.5">
            <p>
                <code className="font-medium">{name}</code>{' '}
                <span className="break-words text-muted">{typeName(document, schema)}</span>
                {required && <span> · {t('obligatorio')}</span>}
                {description && <span className="text-muted"> · {description}</span>}
            </p>
            <Fields document={document} schema={schema} seen={seen} />
        </li>
    );
}
