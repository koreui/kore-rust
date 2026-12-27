import { mkdir, readdir, rm, writeFile } from 'node:fs/promises';
import { join } from 'node:path';
import type { Locator, Page } from '@playwright/test';
import { test as base } from '../fixtures';
import type { Harness } from '../fixtures/harness';
import { root } from '../support/env';

const directory = join(root, 'docs/manual');

interface Cover {
    /** El nombre del archivo y el prefijo de sus capturas. Empieza por el número de orden. */
    slug: string;
    title: string;
    /** A quién le sirve, en una línea. */
    audience: string;
    introduction: string;
}

interface StepOptions {
    /** La página entera y no sólo lo que cabe en la ventana. */
    fullPage?: boolean;
    /** Sólo este elemento. */
    crop?: Locator;
    note?: string;
}

/** Escribe una guía a medida que se recorre la aplicación. */
export class Guide {
    private readonly blocks: string[] = [];
    private steps = 0;

    constructor(
        private readonly page: Page,
        private readonly cover: Cover,
    ) {}

    chapter(title: string, introduction: string) {
        this.blocks.push(`## ${title}`, introduction);
    }

    /** Hace `action` y fotografía cómo queda la pantalla. */
    async step(title: string, text: string, action: () => Promise<unknown>, options: StepOptions = {}) {
        await action();
        await this.write(title, text, options);
    }

    /** Fotografía la pantalla con `target` recuadrado y después lo pulsa. */
    async press(title: string, text: string, target: Locator, options: StepOptions = {}) {
        await target.scrollIntoViewIfNeeded();
        await target.evaluate((element: HTMLElement) => {
            element.style.outline = '3px solid #dc2626';
            element.style.outlineOffset = '3px';
        });
        await this.write(title, text, options);
        await target.evaluate((element: HTMLElement) => {
            element.style.outline = '';
            element.style.outlineOffset = '';
        });
        await target.click();
    }

    async save() {
        const { slug, title, audience, introduction } = this.cover;

        await writeFile(
            join(directory, `${slug}.md`),
            `${[`# ${title}`, `> ${audience}`, introduction, ...this.blocks].join('\n\n')}\n`,
        );
    }

    /** Borra las capturas anteriores: con menos pasos que antes, sobrarían. */
    async clear() {
        const images = join(directory, 'images');
        await mkdir(images, { recursive: true });

        const stale = (await readdir(images)).filter((name) => name.startsWith(`${this.cover.slug}-`));
        await Promise.all(stale.map((name) => rm(join(images, name))));
    }

    private async write(title: string, text: string, { fullPage = false, crop, note }: StepOptions) {
        this.steps += 1;
        const image = `images/${this.cover.slug}-${String(this.steps).padStart(2, '0')}.png`;
        const path = join(directory, image);

        await this.page.waitForLoadState('networkidle');
        await (crop
            ? crop.screenshot({ path, animations: 'disabled' })
            : this.page.screenshot({ path, animations: 'disabled', fullPage }));

        this.blocks.push(`### ${this.steps}. ${title}`, text, `![${title}](${image})`);

        if (note) {
            this.blocks.push(`> ${note}`);
        }
    }
}

type Walk = (tools: { page: Page; harness: Harness; guide: Guide }) => Promise<void>;

/** Una guía del manual. Si el recorrido falla no se escribe: el manual nunca cuenta algo que ya no pasa. */
export function guide(cover: Cover, walk: Walk) {
    base(cover.title, async ({ page, harness }) => {
        const guide = new Guide(page, cover);

        await guide.clear();
        await walk({ page, harness, guide });
        await guide.save();
    });
}
