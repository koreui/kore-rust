import type { ReactNode } from 'react';
import { useFeature } from '@/lib/use-feature';
import type { Feature as FeatureName } from '@/types/generated/Feature';

interface Props {
    name: FeatureName;
    fallback?: ReactNode;
    children: ReactNode;
}

export function Feature({ name, fallback = null, children }: Props) {
    return useFeature(name) ? children : fallback;
}
