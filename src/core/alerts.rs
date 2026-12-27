use laravel::mail::{self, Mailable};

/// Un aviso para quien opera la instalación, no para sus usuarios.
#[derive(Mailable)]
#[mail(subject = "{title}", view = "mail.operations-alert")]
pub struct OperationsAlert {
    pub title: String,
    pub lines: Vec<String>,
}

/// Se manda en el acto y no en cola: lo que se avisa puede ser que la cola no funciona.
pub async fn alert(to: &str, title: String, lines: Vec<String>) -> laravel::Result<()> {
    mail::to(to).send(OperationsAlert { title, lines }).await?;

    Ok(())
}
