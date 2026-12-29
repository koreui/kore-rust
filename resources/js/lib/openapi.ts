/** Lo que el visor usa de una especificación OpenAPI 3.1, ya aplanado para pintarlo. */

export interface Schema {
    $ref?: string;
    type?: string | string[];
    format?: string;
    description?: string;
    enum?: unknown[];
    properties?: Record<string, Schema>;
    required?: string[];
    items?: Schema;
    oneOf?: Schema[];
    allOf?: Schema[];
    additionalProperties?: Schema | boolean;
}

export interface Parameter {
    name: string;
    in: string;
    description?: string;
    required?: boolean;
    schema?: Schema;
}

type Content = Record<string, { schema?: Schema }>;

interface RawOperation {
    tags?: string[];
    summary?: string;
    description?: string;
    parameters?: Parameter[];
    requestBody?: { content?: Content };
    responses: Record<string, { description?: string; content?: Content }>;
    security?: Record<string, string[]>[];
}

export const methods = ['get', 'post', 'put', 'patch', 'delete'] as const;

export interface Document {
    info: { title: string; version: string };
    paths: Record<string, Partial<Record<(typeof methods)[number], RawOperation>>>;
    components?: { schemas?: Record<string, Schema> };
}

export interface Operation {
    method: (typeof methods)[number];
    path: string;
    summary?: string;
    description?: string;
    parameters: Parameter[];
    body?: Schema;
    responses: { status: string; description?: string; schema?: Schema }[];
    isPublic: boolean;
}

export function byTag(document: Document): [string, Operation[]][] {
    const groups = new Map<string, Operation[]>();

    for (const [path, item] of Object.entries(document.paths)) {
        for (const method of methods) {
            const operation = item[method];

            if (!operation) {
                continue;
            }

            const tag = operation.tags?.[0] ?? 'API';

            groups.set(tag, [
                ...(groups.get(tag) ?? []),
                {
                    method,
                    path,
                    summary: operation.summary,
                    description: operation.description,
                    parameters: operation.parameters ?? [],
                    body: firstSchema(operation.requestBody?.content),
                    responses: Object.entries(operation.responses)
                        .map(([status, { description, content }]) => ({
                            status,
                            description,
                            schema: firstSchema(content),
                        }))
                        .sort((a, b) => a.status.localeCompare(b.status)),
                    isPublic: (operation.security ?? []).every((scheme) => Object.keys(scheme).length === 0),
                },
            ]);
        }
    }

    return [...groups];
}

function firstSchema(content?: Content) {
    return Object.values(content ?? {})[0]?.schema;
}

export function resolve(document: Document, schema: Schema): Schema {
    const name = schema.$ref?.split('/').pop();

    return name ? (document.components?.schemas?.[name] ?? {}) : schema;
}

/** El objeto que hay detrás de una referencia, una lista, un opcional o una composición. */
export function shape(document: Document, schema: Schema): Schema {
    const resolved = resolve(document, schema);

    if (resolved.items) {
        return shape(document, resolved.items);
    }

    const optional = resolved.oneOf?.find(({ type }) => type !== 'null');

    if (optional) {
        return shape(document, optional);
    }

    if (resolved.allOf) {
        const parts = resolved.allOf.map((part) => shape(document, part));

        return {
            properties: Object.assign({}, ...parts.map(({ properties }) => properties)),
            required: parts.flatMap(({ required }) => required ?? []),
        };
    }

    return resolved;
}

export interface SchemaField {
    name: string;
    schema: Schema;
    required?: boolean;
    description?: string;
    /** Los objetos que ya se están pintando: uno que se contiene a sí mismo no se repite. */
    seen?: Schema[];
}

export function fieldsOf(document: Document, schema: Schema, seen: Schema[] = []): SchemaField[] {
    const object = shape(document, schema);

    if (!object.properties || seen.includes(object)) {
        return [];
    }

    return Object.entries(object.properties).map(([name, property]) => ({
        name,
        schema: property,
        required: object.required?.includes(name),
        description: property.description,
        seen: [...seen, object],
    }));
}

export function typeName(document: Document, schema: Schema): string {
    const resolved = resolve(document, schema);

    if (resolved.items) {
        return `${typeName(document, resolved.items)}[]`;
    }

    if (resolved.oneOf) {
        return resolved.oneOf.map((option) => typeName(document, option)).join(' | ');
    }

    if (resolved.enum) {
        return resolved.enum.map((value) => JSON.stringify(value)).join(' | ');
    }

    const type = [resolved.type ?? 'object'].flat().join(' | ');

    return resolved.format ? `${type} (${resolved.format})` : type;
}
