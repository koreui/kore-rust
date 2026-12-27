import type { ReactNode } from 'react';

const colors = {
    neutral: 'text-muted',
    accent: 'text-accent',
    success: 'text-success',
    warning: 'text-warning',
    danger: 'text-danger',
};

export function Badge({ color = 'neutral', children }: { color?: keyof typeof colors; children: ReactNode }) {
    return (
        <span
            className={`inline-flex items-center rounded border border-current/30 px-1.5 py-0.5 text-xs font-medium ${colors[color]}`}
        >
            {children}
        </span>
    );
}
