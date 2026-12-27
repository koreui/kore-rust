use laravel::console::{Console, clap, command};
use laravel::model::create;
use laravel::{db, str};
use tokio::fs;

use super::domains::{central, normalize};
use crate::core::tenancy::is_valid_id;
use crate::models::{Domain, Tenant};

const VARIABLE: &str = "TENANCY_ENABLED=";

/// Enciende los inquilinos: escribe TENANCY_ENABLED=true en .env.
#[command("tenancy:enable")]
async fn enable(console: &mut Console) -> laravel::Result<u8> {
    let path = laravel::config().app.base_path.join(".env");

    if !fs::try_exists(&path).await? {
        console.warn("No se encontró .env: añade TENANCY_ENABLED=true a mano.");

        return Ok(1);
    }

    let content = fs::read_to_string(&path).await?;
    fs::write(&path, enabled(&content)).await?;

    console.success("TENANCY_ENABLED=true escrito en .env.");
    console.line("Próximos pasos:");
    console.line("  1. Pon los dominios de la aplicación central en TENANCY_CENTRAL_DOMAINS.");
    console.line("  2. Ejecuta `migrate` si aún no existen las tablas, y reinicia el servidor y la cola.");
    console.line("  3. Crea el primer inquilino: tenants:create \"Acme\" acme.example.com");
    console.line("  4. Lee docs/modules/tenancy.md: cómo se aíslan los modelos de cada inquilino.");

    Ok(0)
}

fn enabled(content: &str) -> String {
    let mut found = false;
    let mut lines: Vec<String> = content
        .lines()
        .map(|line| {
            if line.trim_start().starts_with(VARIABLE) {
                found = true;
                format!("{VARIABLE}true")
            } else {
                line.to_owned()
            }
        })
        .collect();

    if !found {
        lines.push(format!("{VARIABLE}true"));
    }

    lines.join("\n") + "\n"
}

/// Da de alta un inquilino con su dominio.
#[derive(clap::Parser)]
#[command(name = "tenants:create")]
pub struct CreateTenant {
    /// El nombre del inquilino.
    name: String,
    /// El dominio por el que se le reconoce, sin esquema ni puerto.
    domain: String,
    /// Su identificador (por defecto, un UUID).
    #[arg(long)]
    id: Option<String>,
    #[arg(long)]
    plan: Option<String>,
}

#[laravel::console::command]
impl CreateTenant {
    async fn handle(self, console: &mut Console) -> laravel::Result<u8> {
        let Some(domain) = normalize(&self.domain) else {
            console.error(format!("«{}» no es un dominio válido.", self.domain));

            return Ok(1);
        };

        if central(&laravel::config()).contains(&domain) {
            console.error(format!("{domain} es un dominio de la aplicación central."));

            return Ok(1);
        }

        if Domain::first_where(Domain::domain.eq(&domain)).await?.is_some() {
            console.error(format!("{domain} ya es de otro inquilino."));

            return Ok(1);
        }

        let id = self.id.unwrap_or_else(|| str::uuid().to_string());

        if !is_valid_id(&id) {
            console.error(format!("«{id}» no es un identificador válido: usa a-z, 0-9, - y _."));

            return Ok(1);
        }

        if Tenant::find(id.clone()).await?.is_some() {
            console.error(format!("Ya hay un inquilino con el identificador {id}."));

            return Ok(1);
        }

        db::transaction(async |_| {
            create!(Tenant {
                id: id.clone(),
                name: self.name.clone(),
                plan: self.plan.clone(),
            })
            .await?;
            create!(Domain {
                domain: domain.clone(),
                tenant_id: id.clone(),
            })
            .await?;

            Ok(())
        })
        .await?;

        console.success(format!("Inquilino {id} creado en {domain}."));

        Ok(0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_variable_is_replaced_or_added() {
        assert_eq!(
            enabled("A=1\nTENANCY_ENABLED=false\nB=2\n"),
            "A=1\nTENANCY_ENABLED=true\nB=2\n"
        );
        assert_eq!(enabled("A=1"), "A=1\nTENANCY_ENABLED=true\n");
        assert_eq!(
            enabled("# TENANCY_ENABLED=false\n"),
            "# TENANCY_ENABLED=false\nTENANCY_ENABLED=true\n"
        );
    }
}
