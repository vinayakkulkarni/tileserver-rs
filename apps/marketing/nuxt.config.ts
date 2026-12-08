import tailwindcss from '@tailwindcss/vite';

// Public tracker IDs for tileserver.app (they ship in the HTML; not secrets).
// Override any of them with the matching NUXT_PUBLIC_* env var.
const analytics = {
  gtagId: 'G-8VZZ8BVQXW',
  plausibleApiHost: 'https://analytics.geoql.in',
  plausibleScriptId: 'd3NNFPPEyAv6oSbEaXOd-',
  openpanelClientId: '68c0368a-1260-42fc-a564-23d8b83aa8c8',
  // Comma-separated hostnames that load trackers (preview deploys do not).
  analyticsHosts: 'tileserver.app',
};

// Workers static assets send no security or CORS headers. The route rule
// below sets these three on every response.
const assetHeaders = {
  'x-content-type-options': 'nosniff',
  'referrer-policy': 'strict-origin-when-cross-origin',
  'access-control-allow-origin': '*',
};
// Workers static assets revalidate on each request by default. This gives
// the files in public/ a four-hour cache.
const publicFileCache = {
  'cache-control': 'public, max-age=14400, must-revalidate',
};

export default defineNuxtConfig({
  modules: [
    'shadcn-nuxt',
    '@vueuse/nuxt',
    '@nuxt/eslint',
    '@nuxt/fonts',
    '@nuxt/icon',
    '@nuxtjs/color-mode',
    'motion-v/nuxt',
    '@nuxt/scripts',
    '@openpanel/nuxt',
  ],

  runtimeConfig: {
    public: {
      baseUrl: process.env.NUXT_PUBLIC_BASE_URL || 'https://tileserver.app',
      ...analytics,
    },
  },

  // Starts disabled; app/plugins/6.openpanel.client.ts enables it once the
  // tracker gate passes (real browser on an allowed host).
  openpanel: {
    clientId: analytics.openpanelClientId,
    apiUrl: 'https://events.geoql.in/api',
    trackScreenViews: true,
    trackOutgoingLinks: true,
    trackAttributes: true,
    disabled: true,
  },

  devtools: { enabled: false },

  app: {
    head: {
      htmlAttrs: { lang: 'en' },
      title:
        'Tileserver RS - One Binary for Vector, Raster, COG and PostGIS Tiles',
      meta: [
        { charset: 'utf-8' },
        { name: 'viewport', content: 'width=device-width, initial-scale=1' },
        {
          name: 'description',
          content:
            'One Rust binary that replaces martin, tileserver-gl and titiler: vector tiles, raster rendering, COG/STAC, DEM terrain, PostGIS and OGC APIs.',
        },
        {
          name: 'keywords',
          content:
            'tileserver, vector tiles, pmtiles, mbtiles, maplibre, rust, gis, mapping, tile server',
        },
        { name: 'theme-color', content: '#111119' },
        {
          property: 'og:title',
          content:
            'Tileserver RS - One Binary for Vector, Raster, COG and PostGIS Tiles',
        },
        {
          property: 'og:description',
          content:
            'One Rust binary that replaces martin, tileserver-gl and titiler: vector tiles, raster rendering, COG/STAC, DEM terrain, PostGIS and OGC APIs.',
        },
        { property: 'og:type', content: 'website' },
        { property: 'og:url', content: 'https://tileserver.app' },
        { name: 'twitter:card', content: 'summary_large_image' },
        {
          name: 'twitter:title',
          content:
            'Tileserver RS - One Binary for Vector, Raster, COG and PostGIS Tiles',
        },
        {
          name: 'twitter:description',
          content:
            'One Rust binary that replaces martin, tileserver-gl and titiler: vector tiles, raster rendering, COG/STAC, DEM terrain, PostGIS and OGC APIs.',
        },
      ],
      link: [
        { rel: 'icon', type: 'image/svg+xml', href: '/favicon.svg' },
        { rel: 'icon', type: 'image/x-icon', href: '/favicon.ico' },
      ],
    },
  },

  css: ['~/assets/css/tailwind.css'],

  colorMode: {
    classSuffix: '',
    preference: 'dark',
    fallback: 'dark',
  },

  fonts: {
    providers: {
      google: false,
      fontshare: false,
      bunny: false,
      fontsource: false,
      adobe: false,
    },
    families: [
      {
        name: 'General Sans',
        src: '/fonts/general-sans-200.woff2',
        weight: 200,
      },
      {
        name: 'General Sans',
        src: '/fonts/general-sans-300.woff2',
        weight: 300,
      },
      {
        name: 'General Sans',
        src: '/fonts/general-sans-400.woff2',
        weight: 400,
      },
      {
        name: 'General Sans',
        src: '/fonts/general-sans-500.woff2',
        weight: 500,
      },
      {
        name: 'General Sans',
        src: '/fonts/general-sans-600.woff2',
        weight: 600,
      },
      {
        name: 'General Sans',
        src: '/fonts/general-sans-700.woff2',
        weight: 700,
      },
      { name: 'Switzer', src: '/fonts/switzer-300.woff2', weight: 300 },
      { name: 'Switzer', src: '/fonts/switzer-400.woff2', weight: 400 },
      { name: 'Switzer', src: '/fonts/switzer-500.woff2', weight: 500 },
      { name: 'Switzer', src: '/fonts/switzer-600.woff2', weight: 600 },
      { name: 'Switzer', src: '/fonts/switzer-700.woff2', weight: 700 },
      {
        name: 'JetBrains Mono',
        src: '/fonts/jetbrains-mono-latin.woff2',
        weight: [100, 800],
      },
      {
        name: 'JetBrains Mono',
        src: '/fonts/jetbrains-mono-latin-italic.woff2',
        weight: [100, 800],
        style: 'italic',
      },
      {
        name: 'Source Serif 4',
        src: '/fonts/source-serif-4-latin.woff2',
        weight: [200, 900],
      },
      {
        name: 'Source Serif 4',
        src: '/fonts/source-serif-4-latin-italic.woff2',
        weight: [200, 900],
        style: 'italic',
      },
    ],
  },

  future: {
    compatibilityVersion: 4,
  },

  experimental: {
    typedPages: true,
    viewTransition: true,
  },

  compatibilityDate: '2025-06-28',

  routeRules: {
    '/**': { headers: assetHeaders },
    '/fonts/**': { headers: publicFileCache },
    '/videos/**': { headers: publicFileCache },
  },

  nitro: {
    preset: 'cloudflare_module',
    cloudflare: {
      // Nitro writes .output/server/wrangler.json from the block below, so
      // this file is the only place that holds the Worker settings.
      deployConfig: true,
      nodeCompat: true,
      wrangler: {
        name: 'tileserver-marketing',
        compatibility_date: '2026-12-01',
        // tileserver.app is the only entry point. Without this, each
        // `wrangler deploy` turns tileserver-marketing.<account>.workers.dev
        // back on.
        workers_dev: false,
        routes: [{ pattern: 'tileserver.app', custom_domain: true }],
        observability: { enabled: true },
      },
    },
    prerender: {
      crawlLinks: true,
      routes: ['/'],
    },
  },

  vite: {
    plugins: [tailwindcss()],
    ssr: {
      external: ['ogl'],
    },
  },

  typescript: {
    strict: true,
    typeCheck: false,
  },

  shadcn: {
    prefix: '',
    componentDir: '@/components/ui',
  },
});
