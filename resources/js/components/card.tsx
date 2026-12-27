import type { ReactNode } from 'react';

interface Props {
    title?: string;
    description?: string;
    actions?: ReactNode;
    children: ReactNode;
}

export function Card({ title, description, actions, children }: Props) {
    return (
        <section className="grid gap-4 rounded-lg border border-line bg-surface p-5">
            {title && (
                <div className="flex flex-wrap items-start justify-between gap-3">
                    <div>
                        <h2 className="font-semibold">{title}</h2>
                        {description && <p className="mt-1 text-sm text-muted">{description}</p>}
                    </div>
                    {actions}
                </div>
            )}
            {children}
        </section>
    );
}
