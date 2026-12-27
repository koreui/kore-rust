// Une las guías de docs/manual en un HTML y lo imprime con el Chromium de Playwright: docs/manual/manual.pdf
import { readdir, readFile, writeFile } from 'node:fs/promises';
import { dirname, join } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { chromium } from '@playwright/test';
import { marked } from 'marked';

const directory = join(dirname(fileURLToPath(import.meta.url)), '../docs/manual');
const names = (await readdir(directory)).filter((name) => name.endsWith('.md') && name !== 'README.md').sort();

if (names.length === 0) {
    console.error('No hay ninguna guía en docs/manual. Genera antes el manual con «npm run manual».');
    process.exit(1);
}

const guides = await Promise.all(
    names.map(async (name) => {
        const markdown = await readFile(join(directory, name), 'utf8');

        return {
            slug: name.replace('.md', ''),
            title: markdown.match(/^# (.+)$/m)?.[1] ?? name,
            audience: markdown.match(/^> (.+)$/m)?.[1] ?? '',
            body: marked.parse(markdown),
        };
    }),
);

const html = `<!doctype html>
<html lang="es">
<meta charset="utf-8">
<title>Manual de usuario</title>
<style>
    body { margin: 0; font: 10.5pt/1.55 system-ui, sans-serif; color: #27272a; }
    h1 { margin: 0 0 4mm; font-size: 22pt; line-height: 1.2; }
    h2 { margin: 9mm 0 3mm; padding-top: 4mm; border-top: 1px solid #e4e4e7; font-size: 14pt; }
    h3 { margin: 6mm 0 2mm; font-size: 11pt; }
    h2, h3, h2 + p, h3 + p { break-after: avoid; }
    p { margin: 0 0 3mm; }
    p:has(> img) { break-inside: avoid; }
    img { display: block; max-width: 80%; max-height: 190mm; margin: 0 auto; border: 1px solid #e4e4e7; border-radius: 4px; }
    blockquote { margin: 0 0 4mm; padding-left: 4mm; border-left: 3px solid #e4e4e7; color: #52525b; }
    blockquote p { margin: 0; }
    section { break-before: page; }
    a { color: inherit; }
    li { margin-bottom: 3mm; }
</style>
<h1>Manual de usuario</h1>
<p>Cada captura sale de un recorrido hecho en la aplicación. Los nombres y correos son ficticios.</p>
<ol>${guides.map(({ slug, title, audience }) => `<li><a href="#${slug}"><strong>${title}</strong></a><br>${audience}</li>`).join('')}</ol>
${guides.map(({ slug, body }) => `<section id="${slug}">${body}</section>`).join('\n')}
</html>`;

// En la misma carpeta que las guías, para que encuentre sus imágenes...
const page = join(directory, 'manual.html');
await writeFile(page, html);

const browser = await chromium.launch();

try {
    const tab = await browser.newPage();
    await tab.goto(pathToFileURL(page).href, { waitUntil: 'load' });
    await tab.pdf({
        path: join(directory, 'manual.pdf'),
        format: 'Letter',
        margin: { top: '18mm', right: '16mm', bottom: '20mm', left: '16mm' },
        printBackground: true,
        displayHeaderFooter: true,
        headerTemplate: '<span></span>',
        footerTemplate:
            '<div style="width:100%;padding:0 16mm;font-size:7pt;color:#71717a;text-align:right"><span class="pageNumber"></span> / <span class="totalPages"></span></div>',
    });
} finally {
    await browser.close();
}

console.log(`Manual con ${guides.length} guía(s) en docs/manual/manual.pdf`);
