import { defineEventHandler, setResponseHeader } from 'h3';
import { useRuntimeConfig } from 'nuxt/server';
import { buildSitemap } from '../../config/seo';

// Prerendered at build time (see nitro.prerender in nuxt.config.ts), so
// the Worker serves it as a static asset.
export default defineEventHandler((event) => {
  const { sitemapRoutes } = useRuntimeConfig();
  setResponseHeader(event, 'content-type', 'application/xml; charset=utf-8');
  return buildSitemap(sitemapRoutes);
});
