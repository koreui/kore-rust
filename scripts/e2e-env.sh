# Carga .env.e2e en el entorno. Se usa con `source`, desde la raíz del proyecto.
#
#   E2E_PORT=8031                        otro puerto
#   E2E_DATABASE_URL=postgres://…_e2e    otra base (CI)

set -a
source ./.env.e2e
DATABASE_URL="${E2E_DATABASE_URL:-$DATABASE_URL}"
SERVER_PORT="${E2E_PORT:-$SERVER_PORT}"
APP_URL="http://localhost:$SERVER_PORT"
set +a
