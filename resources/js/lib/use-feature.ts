import { usePage } from '@inertiajs/react';
import type { Feature } from '@/types/generated/Feature';

/** Sólo decide qué se muestra. Quien cierra la ruta es `require_feature` en el servidor. */
export function useFeature(feature: Feature) {
    return usePage().props.features[feature];
}
