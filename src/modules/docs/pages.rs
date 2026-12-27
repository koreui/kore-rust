use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use super::links::repository_url;
use super::markdown::render;
use super::repository::{INDEX, entries, read};
use crate::config::docs::Docs;

pub async fn index() -> laravel::Result<Page> {
    let page = page(INDEX).await?;

    Ok(page.with("entries", entries().await?))
}

pub async fn show(Params(path): Params<String>) -> laravel::Result<Page> {
    page(&path).await
}

async fn page(path: &str) -> laravel::Result<Page> {
    let config = laravel::config().section::<Docs>().clone();
    let repository = config.repository_url.as_deref().filter(|url| !url.is_empty());
    let document = render(&read(path).await?, path, repository);

    Ok(inertia::render(
        "docs/Show",
        props! {
            document,
            source_url => repository.map(|url| repository_url(url, &format!("docs/{path}.md"))),
            entries => None::<()>,
        },
    ))
}
