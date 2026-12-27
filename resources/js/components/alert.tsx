import { CircleAlert, CircleCheck, Info, TriangleAlert } from 'lucide-react';
import type { ReactNode } from 'react';

const types = {
    info: { icon: Info, color: 'text-accent' },
    success: { icon: CircleCheck, color: 'text-success' },
    warning: { icon: TriangleAlert, color: 'text-warning' },
    danger: { icon: CircleAlert, color: 'text-danger' },
};

interface Props {
    type?: keyof typeof types;
    title?: string;
    children?: ReactNode;
}

export function Alert({ type = 'info', title, children }: Props) {
    const { icon: Icon, color } = types[type];

    return (
        <div
            role={type === 'danger' ? 'alert' : 'status'}
            className="flex gap-3 rounded-md border border-line bg-surface px-4 py-3 text-sm"
        >
            <Icon aria-hidden className={`mt-0.5 size-4 shrink-0 ${color}`} />
            <div className="grid gap-0.5">
                {title && <p className="font-medium">{title}</p>}
                {children && <div className="text-muted">{children}</div>}
            </div>
        </div>
    );
}
