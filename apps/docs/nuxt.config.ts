import tailwindcss from '@tailwindcss/vite';
import { contentRoutes } from './config/content-routes.ts';
import { LEGACY_REDIRECTS, pageRoutes, prerenderOptions } from './config/seo.ts';

const routes = pageRoutes(contentRoutes());

// Public tracker IDs for docs.tileserver.app (they ship in the HTML; not
// secrets). Override any of them with the matching NUXT_PUBLIC_* env var.
const analytics = {
  gtagId: 'G-8VZZ8BVQXW',
  plausibleApiHost: 'https://analytics.geoql.in',
  plausibleScriptId: 'IebOlGOoJGQGm96mKPPYF',
  openpanelClientId: '68c0368a-1260-42fc-a564-23d8b83aa8c8',
  // Comma-separated hostnames that load trackers (preview deploys do not).
  analyticsHosts: 'docs.tileserver.app',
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
    '@nuxt/content',
    '@nuxt/fonts',
    '@nuxt/icon',
    '@nuxt/eslint',
    '@nuxtjs/color-mode',
    '@vueuse/nuxt',
    'motion-v/nuxt',
    'shadcn-nuxt',
    '@nuxt/scripts',
    '@openpanel/nuxt',
  ],

  devtools: { enabled: false },

  app: {
    head: {
      htmlAttrs: { lang: 'en' },
      title: 'Tileserver RS Docs - High-Performance Vector Tile Server',
      meta: [
        { charset: 'utf-8' },
        { name: 'viewport', content: 'width=device-width, initial-scale=1' },
        {
          name: 'description',
          content:
            'Documentation for tileserver-rs, a high-performance vector tile server built in Rust.',
        },
        {
          name: 'theme-color',
          content: '#111119',
          media: '(prefers-color-scheme: dark)',
        },
        {
          name: 'theme-color',
          content: '#ffffff',
          media: '(prefers-color-scheme: light)',
        },
      ],
      link: [
        { rel: 'icon', type: 'image/svg+xml', href: '/favicon.svg' },
        { rel: 'icon', type: 'image/x-icon', href: '/favicon.ico' },
      ],
    },
  },

  css: ['~/assets/css/main.css'],

  colorMode: {
    classSuffix: '',
    preference: 'dark',
    fallback: 'dark',
  },

  content: {
    build: {
      markdown: {
        highlight: {
          theme: {
            light: 'material-theme-lighter',
            default: 'material-theme',
            dark: 'material-theme-palenight',
          },
          langs: [
            'bash',
            'json',
            'js',
            'ts',
            'html',
            'css',
            'vue',
            'shell',
            'md',
            'yaml',
            'toml',
            'rust',
            'docker',
          ],
        },
      },
    },
    database: {
      type: 'd1',
      bindingName: 'DB',
    },
  },

  runtimeConfig: {
    // Server-only: page list for server/routes/sitemap.xml.ts.
    sitemapRoutes: routes,
    public: {
      baseUrl: process.env.NUXT_PUBLIC_BASE_URL || 'https://docs.tileserver.app',
      ...analytics,
    },
  },

  // Old URLs 301 to the page that now holds their content (see
  // config/seo.ts), so bookmarks and search indexes do not 404.
  routeRules: {
    '/**': { headers: assetHeaders },
    '/fonts/**': { headers: publicFileCache },
    ...Object.fromEntries(
      Object.entries(LEGACY_REDIRECTS).map(([from, to]) => [
        from,
        { redirect: { to, statusCode: 301 } },
      ]),
    ),
  },

  compatibilityDate: '2025-07-18',

  // Nuxt 5 builds with Nitro 3 by default. @nuxt/content 3 needs h3 v1, and on
  // Nitro 3 its database check hangs when a cold Worker gets several requests.
  server: { builder: '@nuxt/nitropack-server' },

  nitro: {
    preset: 'cloudflare_module',
    cloudflare: {
      // Nitro writes .output/server/wrangler.json from the block below, so
      // this file is the only place that holds the Worker settings.
      deployConfig: true,
      nodeCompat: true,
      wrangler: {
        name: 'tileserver-rs-docs',
        compatibility_date: '2026-12-01',
        // docs.tileserver.app is the only entry point. Without this, each
        // `wrangler deploy` turns tileserver-rs-docs.<account>.workers.dev
        // back on.
        workers_dev: false,
        routes: [{ pattern: 'docs.tileserver.app', custom_domain: true }],
        // Nuxt Content keeps its page index in this D1 database.
        d1_databases: [
          {
            binding: 'DB',
            database_name: 'tileserver-rs-docs-db',
            database_id: '97d9634c-9939-4be6-a34b-5a4d825ed72d',
          },
        ],
        observability: { enabled: true },
      },
    },
    prerender: prerenderOptions(routes),
    replace: {
      'process.stdout': 'undefined',
    },
  },

  vite: {
    plugins: [tailwindcss()],
    optimizeDeps: {
      include: [
        '@lucide/vue',
        'ogl',
        'clsx',
        'tailwind-merge',
      ],
    },
    ssr: {
      external: ['ogl'],
    },
  },

  typescript: {
    strict: true,
    typeCheck: false,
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
      { name: 'General Sans', src: '/fonts/general-sans-200.woff2', weight: 200 },
      { name: 'General Sans', src: '/fonts/general-sans-300.woff2', weight: 300 },
      { name: 'General Sans', src: '/fonts/general-sans-400.woff2', weight: 400 },
      { name: 'General Sans', src: '/fonts/general-sans-500.woff2', weight: 500 },
      { name: 'General Sans', src: '/fonts/general-sans-600.woff2', weight: 600 },
      { name: 'General Sans', src: '/fonts/general-sans-700.woff2', weight: 700 },
      { name: 'Switzer', src: '/fonts/switzer-300.woff2', weight: 300 },
      { name: 'Switzer', src: '/fonts/switzer-400.woff2', weight: 400 },
      { name: 'Switzer', src: '/fonts/switzer-500.woff2', weight: 500 },
      { name: 'Switzer', src: '/fonts/switzer-600.woff2', weight: 600 },
      { name: 'Switzer', src: '/fonts/switzer-700.woff2', weight: 700 },
      { name: 'JetBrains Mono', src: '/fonts/jetbrains-mono-latin.woff2', weight: [100, 800] },
      { name: 'JetBrains Mono', src: '/fonts/jetbrains-mono-latin-italic.woff2', weight: [100, 800], style: 'italic' },
      { name: 'Source Serif 4', src: '/fonts/source-serif-4-latin.woff2', weight: [200, 900] },
      { name: 'Source Serif 4', src: '/fonts/source-serif-4-latin-italic.woff2', weight: [200, 900], style: 'italic' },
    ],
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

  shadcn: {
    prefix: '',
    componentDir: './app/components/ui',
  },
});
