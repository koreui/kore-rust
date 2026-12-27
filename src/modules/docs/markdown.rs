use std::collections::HashMap;

use pulldown_cmark::{CowStr, Event, HeadingLevel, Options, Parser, Tag, TagEnd, html};
use serde::Serialize;

use super::links::{Target, rewrite};

#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct Heading {
    pub id: String,
    pub text: String,
}

/// Un documento listo para pintar. El título se separa del cuerpo porque es el `<h1>` de la página.
#[derive(Debug, Serialize)]
pub struct Document {
    pub path: String,
    pub title: String,
    pub html: String,
    /// Los `##`, para el índice lateral.
    pub headings: Vec<Heading>,
}

/// Convierte el Markdown en HTML seguro: descarta el HTML crudo y los enlaces con esquemas que
/// ejecutan código. Trabaja sobre el árbol, así que no toca los enlaces escritos dentro de código.
pub fn render(source: &str, path: &str, repository: Option<&str>) -> Document {
    let mut events: Vec<Event> = Parser::new_ext(
        source,
        Options::ENABLE_TABLES | Options::ENABLE_STRIKETHROUGH | Options::ENABLE_TASKLISTS,
    )
    .filter(|event| {
        !matches!(
            event,
            Event::Html(_) | Event::InlineHtml(_) | Event::Start(Tag::HtmlBlock) | Event::End(TagEnd::HtmlBlock)
        )
    })
    .collect();

    let title = take_title(&mut events);
    let headings = anchor_headings(&mut events);
    let mut body = String::new();
    html::push_html(&mut body, rewrite_links(events, path, repository).into_iter());

    Document {
        path: path.to_owned(),
        title: title.unwrap_or_else(|| path.to_owned()),
        html: body,
        headings,
    }
}

/// El título de un documento sin renderizar su cuerpo.
pub fn title(source: &str) -> Option<String> {
    let mut opening: Vec<Event> = Vec::new();

    for event in Parser::new(source) {
        let ends = matches!(event, Event::End(_));
        opening.push(event);

        if ends
            && opening
                .iter()
                .any(|event| matches!(event, Event::Start(Tag::Heading { .. })))
        {
            break;
        }

        if !matches!(opening.first(), Some(Event::Start(Tag::Heading { .. }))) {
            break;
        }
    }

    take_title(&mut opening)
}

fn take_title(events: &mut Vec<Event>) -> Option<String> {
    if !matches!(
        events.first(),
        Some(Event::Start(Tag::Heading {
            level: HeadingLevel::H1,
            ..
        }))
    ) {
        return None;
    }

    let end = heading_end(events, 0);
    let text = text_of(&events[..end]);
    events.drain(..=end.min(events.len() - 1));

    (!text.is_empty()).then_some(text)
}

fn anchor_headings(events: &mut [Event]) -> Vec<Heading> {
    let mut headings = Vec::new();
    let mut taken: HashMap<String, usize> = HashMap::new();

    for start in 0..events.len() {
        if !matches!(events[start], Event::Start(Tag::Heading { .. })) {
            continue;
        }

        let text = text_of(&events[start..heading_end(events, start)]);
        let slug = slug(&text);

        let Event::Start(Tag::Heading { level, id, .. }) = &mut events[start] else {
            continue;
        };

        if slug.is_empty() {
            continue;
        }

        // Igual que GitHub: el segundo encabezado repetido lleva `-1`...
        let repeats = taken.entry(slug.clone()).or_default();
        let anchor = if *repeats == 0 {
            slug
        } else {
            format!("{slug}-{repeats}")
        };
        *repeats += 1;
        *id = Some(CowStr::from(anchor.clone()));

        if *level == HeadingLevel::H2 {
            headings.push(Heading { id: anchor, text });
        }
    }

    headings
}

fn heading_end(events: &[Event], start: usize) -> usize {
    events[start..]
        .iter()
        .position(|event| matches!(event, Event::End(TagEnd::Heading(_))))
        .map_or(events.len(), |length| start + length)
}

fn text_of(events: &[Event]) -> String {
    let text: String = events
        .iter()
        .filter_map(|event| match event {
            Event::Text(text) | Event::Code(text) => Some(text.as_ref()),
            Event::SoftBreak | Event::HardBreak => Some(" "),
            _ => None,
        })
        .collect();

    text.trim().to_owned()
}

/// El ancla que genera GitHub: conserva acentos y no junta los guiones.
fn slug(text: &str) -> String {
    text.to_lowercase()
        .chars()
        .filter(|character| character.is_alphanumeric() || character.is_whitespace() || matches!(character, '_' | '-'))
        .map(|character| if character.is_whitespace() { '-' } else { character })
        .collect::<String>()
        .trim_matches('-')
        .to_owned()
}

fn rewrite_links<'a>(events: Vec<Event<'a>>, path: &str, repository: Option<&str>) -> Vec<Event<'a>> {
    let mut kept = Vec::with_capacity(events.len());
    // Si cada enlace o imagen abierto conserva su etiqueta...
    let mut open = Vec::new();

    for mut event in events {
        match &mut event {
            Event::Start(Tag::Link { dest_url, .. } | Tag::Image { dest_url, .. }) => {
                let target = rewrite(path, dest_url, repository);
                open.push(matches!(target, Target::Url(_)));

                let Target::Url(url) = target else {
                    continue;
                };

                *dest_url = CowStr::from(url);
            }
            Event::End(TagEnd::Link | TagEnd::Image) if !open.pop().unwrap_or(true) => continue,
            _ => {}
        }

        kept.push(event);
    }

    kept
}

#[cfg(test)]
mod tests {
    use super::*;

    fn html(source: &str) -> String {
        render(
            source,
            "architecture/overview",
            Some("https://github.com/acme/kore-rust"),
        )
        .html
    }

    #[test]
    fn slugs_match_the_ones_github_generates() {
        for (text, expected) in [
            ("Autorización", "autorización"),
            ("Magic links (OTP)", "magic-links-otp"),
            ("Backups (spatie/laravel-backup)", "backups-spatielaravel-backup"),
            (
                "R11 · Un toggle sólo existe si alguien lo lee",
                "r11--un-toggle-sólo-existe-si-alguien-lo-lee",
            ),
        ] {
            assert_eq!(slug(text), expected);
        }
    }

    #[test]
    fn the_title_leaves_the_body() {
        let document = render(
            "# Reglas de `arquitectura`\n\nUn párrafo.\n",
            "architecture/rules",
            None,
        );

        assert_eq!(document.title, "Reglas de arquitectura");
        assert_eq!(document.html, "<p>Un párrafo.</p>\n");
        assert_eq!(title("\n# Uno\n\n# Dos").as_deref(), Some("Uno"));
    }

    #[test]
    fn without_a_title_the_path_is_used() {
        let document = render("Sin título.\n\n```sh\n# comentario\n```\n", "guides/crud", None);

        assert_eq!(document.title, "guides/crud");
        assert!(document.html.contains("Sin título."));
        assert_eq!(title("Sin título.\n\n# Tarde"), None);
        assert_eq!(title("## Segundo nivel"), None);
        assert_eq!(title(""), None);
    }

    #[test]
    fn headings_share_their_ids_with_the_index() {
        let document = render(
            "# Título\n\n## Primera\n\n### Ignorada\n\n## Segunda\n\n## Primera\n",
            "x",
            None,
        );
        let ids: Vec<_> = document.headings.iter().map(|heading| heading.id.as_str()).collect();

        assert_eq!(ids, ["primera", "segunda", "primera-1"]);
        assert_eq!(document.headings[0].text, "Primera");
        assert!(document.html.contains(r#"<h2 id="primera">"#));
        assert!(document.html.contains(r#"<h2 id="primera-1">"#));
        assert!(document.html.contains(r#"<h3 id="ignorada">"#));
    }

    #[test]
    fn tables_and_code_fences_are_rendered() {
        let html = html("| Regla | Qué |\n|---|---|\n| R1 | una |\n\n```rust\nlet x = 1;\n```\n");

        assert!(html.contains("<th>Regla</th>"));
        assert!(html.contains("<td>R1</td>"));
        assert!(html.contains(r#"<pre><code class="language-rust">"#));
    }

    #[test]
    fn links_are_rewritten_except_inside_code() {
        let html = html(
            "[reglas](rules.md#r5), [cambios](../../CHANGELOG.md), [laravel](https://laravel.com) y `[a](b.md)`\n\n```md\n[c](d.md)\n```\n",
        );

        assert!(html.contains(r#"href="/docs/architecture/rules#r5""#));
        assert!(html.contains(r#"href="https://github.com/acme/kore-rust/blob/main/CHANGELOG.md""#));
        assert!(html.contains(r#"href="https://laravel.com""#));
        assert!(html.contains("<code>[a](b.md)</code>"));
        assert!(html.contains("[c](d.md)"));
        assert_eq!(html.matches("href=").count(), 3);
    }

    #[test]
    fn nothing_that_runs_code_reaches_the_html() {
        let html = html(
            "<script>alert(1)</script>\n\n<div onclick=\"robar()\">hola</div>\n\nx <img src=x onerror=robar()> y\n\n[pulsa](javascript:alert(1)) ![foto](data:text/html,x)\n",
        );

        for forbidden in ["<script", "onclick", "onerror", "javascript:", "data:", "<a", "<img"] {
            assert!(!html.contains(forbidden), "{forbidden} en {html}");
        }

        assert!(html.contains("pulsa"));
    }
}
