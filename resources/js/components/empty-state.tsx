import type { ReactNode } from 'react';

export function EmptyState({ title, children }: { title: string; children?: ReactNode }) {
    return (
        <div className="grid justify-items-start gap-3 rounded-lg border border-dashed border-line px-5 py-8">
            <p className="font-medium">{title}</p>
            {children && <div className="text-sm text-muted">{children}</div>}
        </div>
    );
}
