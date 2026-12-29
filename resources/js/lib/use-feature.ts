import { usePage } from '@inertiajs/vue3';
import { computed } from 'vue';
import type { Feature } from '@/types/generated/Feature';

/** Sólo decide qué se muestra. Quien cierra la ruta es `require_feature` en el servidor. */
export function useFeature(feature: Feature) {
    const page = usePage();

    return computed(() => page.props.features[feature]);
}
