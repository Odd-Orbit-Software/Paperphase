import { build } from 'esbuild';
import { marked } from 'marked';
import { copyFile, readFile, writeFile } from 'node:fs/promises';
await build({ entryPoints: ['src/app.ts'], outfile: 'dist/app.js', bundle: true, minify: true, target: 'es2022', legalComments: 'none' });
await Promise.all(['index.html', 'app.css', 'update-help.html'].map(file => copyFile(`src/${file}`, `dist/${file}`)));

// Keep the full recovery guide usable on the supervisor when the app is down.
const guide = await readFile('../docs/usage/release-updates.md', 'utf8');
const repositoryGuide = 'https://github.com/Odd-Orbit-Software/Paperphase/blob/main/docs/usage/release-updates.md';
marked.use({
  walkTokens(token) {
    if (token.type === 'link' && !token.href.startsWith('#')) {
      token.href = new URL(token.href, repositoryGuide).href;
    }
  },
  renderer: {
    heading({depth, text, tokens}) {
      const id = text.toLowerCase().replace(/[^a-z0-9 -]/g, '').trim().replace(/ +/g, '-');
      return `<h${depth} id="${id}">${this.parser.parseInline(tokens)}</h${depth}>\n`;
    }
  }
});
const html = marked.parse(guide);
await writeFile('dist/update-guide.html', `<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1">
<title>Update Paperphase and plugins</title><link rel="stylesheet" href="/app.css"></head>
<body><main class="update-help"><nav aria-label="Update help"><a href="/help/updates">Update setup and recovery</a></nav>
${html}</main></body></html>\n`);
