import { defineConfig } from 'astro/config';

export default defineConfig({
  output: 'static',
  // Astro 7's default ('jsx') drops a line break before an inline tag, and with it the space: "or<code>claude".
  compressHTML: true,
  // Canonical and OG URLs. SITE_URL is a build variable on the logbook-site Worker (Workers Builds).
  site: process.env.SITE_URL ?? 'http://localhost:4321',
});
