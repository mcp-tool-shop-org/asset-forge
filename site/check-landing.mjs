import assert from 'node:assert/strict';
import { readFileSync, accessSync } from 'node:fs';
import { config } from './src/site-config.ts';

const html = readFileSync(new URL('./dist/index.html', import.meta.url), 'utf8');
const text = value => value.replace(/\s+/g, ' ').trim();
const headings = [...html.matchAll(/<h1\b[^>]*>(.*?)<\/h1>/gs)];
assert.equal(headings.length, 1);
assert.match(headings[0][1], /^\s*Procedural Ship\s*<span\b[^>]*>\s+Geometry\s*<\/span>\s*$/);

const hero = html.match(/<h1\b.*?<\/section>/s)[0];
assert.ok(config.hero.description?.trim());
assert.equal(text(hero.match(/<p\b[^>]*>(.*?)<\/p>/s)[1]), config.hero.description);
assert.match(hero, /<a\b[^>]*href="#quickstart"[^>]*>\s*Quick Start\s*<\/a>/);
assert.match(html, /<section\b[^>]*id="quickstart"/);
assert.match(hero, /<a\b[^>]*href="\/asset-forge\/handbook\/"[^>]*>\s*Handbook\s*<\/a>/);
accessSync(new URL('./dist/handbook/index.html', import.meta.url));

const section = html.match(/<section\b[^>]*id="features".*?<\/section>/s)[0];
const cards = [...section.matchAll(/<h3\b[^>]*>(.*?)<\/h3>\s*<p\b[^>]*>(.*?)<\/p>/gs)];
assert.equal(cards.length, 6);
const { features } = config.sections.find(section => section.kind === 'features');
assert.equal(features.length, cards.length);
for (const [i, [, title, summary]] of cards.entries()) {
  assert.ok(text(title) && text(summary), `Empty feature at index ${i}`);
  assert.equal(text(title), features[i].title);
  assert.equal(text(summary), features[i].desc);
}
