# Documentación de Kore Rust

## Arquitectura

- [Visión general](architecture/overview.md): capas, arranque y recorrido de una petición.
- [Módulos](architecture/module-pattern.md): qué archivos tiene uno y cómo se habla con otro.
- [Toggles](architecture/toggles.md): encender y apagar capacidades.
- [Autorización](architecture/authorization.md): roles, permisos y policies.
- [Reglas](architecture/rules.md): el catálogo y quién verifica cada una.

## Guías

- [Un CRUD completo](guides/crud.md)
- [La API](guides/api.md)
- [Exportar datos](guides/exports.md)
- [Textos e idiomas](guides/i18n.md)

- [Manual de usuario](manual/README.md): cómo se genera y cómo se escribe una guía.

## Calidad y agentes

- [Verificación](quality/pipeline.md): comandos, git hooks y CI.
- [Trabajar con agentes](ai/working-with-ai.md): instrucciones, skills y servidor MCP.

## Operación

- [Despliegue](ops/deployment.md)
- [Copias de seguridad](ops/backups.md): qué se copia y cómo se restaura.
- [Observabilidad](ops/observability.md): salud, errores, trazas y logs.
- [Actualizar un proyecto derivado](ops/upgrading.md)

## Proyecto

- [Decisiones](decisiones.md): qué cambia respecto a kore-laravel y por qué.
- [Hoja de ruta](hoja-de-ruta.md): qué falta y en qué orden.

Cada módulo tiene su documento en `docs/modules/`: qué hace, cómo se enciende y en qué se aparta de kore-laravel.
