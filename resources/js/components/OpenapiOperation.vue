<script setup lang="ts">
import { KoreBadge } from '@kore-ui/vue';
import { ChevronDown } from '@lucide/vue';
import { computed } from 'vue';
import OpenapiField from '@/components/OpenapiField.vue';
import { type Document, fieldsOf, type Operation } from '@/lib/openapi';
import { useT } from '@/lib/t';

const methodColors = {
    get: 'success',
    post: 'primary',
    put: 'warning',
    patch: 'warning',
    delete: 'destructive',
} as const;

const { spec, operation } = defineProps<{ spec: Document; operation: Operation }>();

const t = useT();
const body = computed(() => (operation.body ? fieldsOf(spec, operation.body) : []));
const responses = computed(() =>
    operation.responses.map(({ status, description, schema }) => ({
        status,
        description,
        fields: schema ? fieldsOf(spec, schema) : [],
    })),
);
</script>

<template>
    <details class="group/operation min-w-0 rounded-kore-lg border border-kore-border bg-kore-surface">
        <summary
            class="flex cursor-pointer list-none items-center gap-3 rounded-kore-lg px-4 py-3 transition-colors hover:bg-kore-muted focus-visible:ring-2 focus-visible:ring-kore-ring/50 focus-visible:outline-none [&::-webkit-details-marker]:hidden"
        >
            <span class="flex min-w-0 flex-1 flex-wrap items-center gap-x-3 gap-y-1">
                <KoreBadge :color="methodColors[operation.method]" :label="operation.method.toUpperCase()" />
                <code class="text-sm break-all">{{ operation.path }}</code>
                <span class="text-sm text-kore-muted-fg">{{ operation.summary }}</span>
            </span>
            <ChevronDown
                aria-hidden="true"
                class="size-4 shrink-0 text-kore-muted-fg transition-transform group-open/operation:rotate-180"
            />
        </summary>

        <div class="grid grid-cols-1 gap-5 border-t border-kore-border p-4 text-sm">
            <p v-if="operation.description">{{ operation.description }}</p>
            <p v-if="operation.isPublic" class="text-kore-muted-fg">{{ t('No necesita token.') }}</p>

            <div v-if="operation.parameters.length > 0" class="grid gap-2">
                <h3 class="font-medium">{{ t('Parámetros') }}</h3>
                <ul class="grid gap-1.5">
                    <OpenapiField
                        v-for="{ name, schema = {}, required, description } in operation.parameters"
                        :key="name"
                        :spec="spec"
                        :field="{ name, schema, required, description }"
                    />
                </ul>
            </div>

            <div v-if="operation.body" class="grid gap-2">
                <h3 class="font-medium">{{ t('Cuerpo') }}</h3>
                <ul v-if="body.length > 0" class="grid gap-1.5 border-l border-kore-border pl-3">
                    <OpenapiField v-for="field in body" :key="field.name" :spec="spec" :field="field" />
                </ul>
            </div>

            <div class="grid gap-2">
                <h3 class="font-medium">{{ t('Respuestas') }}</h3>
                <details v-for="{ status, description, fields } in responses" :key="status">
                    <summary class="cursor-pointer py-1">
                        <code>{{ status }}</code> <span class="text-kore-muted-fg">{{ description }}</span>
                    </summary>
                    <ul v-if="fields.length > 0" class="grid gap-1.5 border-l border-kore-border pl-3">
                        <OpenapiField v-for="field in fields" :key="field.name" :spec="spec" :field="field" />
                    </ul>
                </details>
            </div>
        </div>
    </details>
</template>
