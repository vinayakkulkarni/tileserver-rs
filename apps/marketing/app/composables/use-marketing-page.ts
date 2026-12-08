import {
  Zap,
  Globe,
  RefreshCw,
  Database,
  MapIcon,
  HardDrive,
  Layers,
  Image,
  Server,
  Sparkles,
  Terminal,
  BarChart3,
  Upload,
  Cloud,
  BotMessageSquare,
  ShieldCheck,
  Cpu,
  MessageSquare,
  Puzzle,
  FileSpreadsheet,
  Braces,
  Timer,
  Satellite,
  FileCode2,
  Plug,
  FileArchive,
  FolderSync,
  Combine,
  Funnel,
  WandSparkles,
  Frame,
  Share2,
  Package,
  Mountain,
  MountainSnow,
  Activity,
  KeyRound,
  Gauge,
  Radio,
  ScanSearch,
  ChartLine,
} from '@lucide/vue';
import type {
  Feature,
  FeatureCategory,
  FeatureGroup,
  ComparisonColumn,
  ComparisonRow,
  AiBenefit,
  AiChatMessage,
  ApiEndpointGroup,
  PerformanceStat,
} from '~/types/marketing';
import { useAnalytics } from './use-analytics';

export function useMarketingPage() {
  const installCommand = 'brew install vinayakkulkarni/tap/tileserver-rs';
  const { copied, copy } = useClipboard({ copiedDuring: 2000 });
  const { track } = useAnalytics();

  async function copyToClipboard() {
    await copy(installCommand);
    track('install_command_copied', { location: 'hero', method: 'homebrew' });
  }

  const features: Feature[] = [
    {
      icon: Zap,
      title: 'Blazing Fast',
      description:
        'Built in Rust for maximum performance. Serve tiles with sub-millisecond latency.',
      category: 'Rendering',
    },
    {
      icon: Globe,
      title: 'PMTiles & MBTiles',
      description:
        'Native support for modern PMTiles and classic MBTiles tile archives with MVT and MLT format support.',
      category: 'Data formats',
    },
    {
      icon: RefreshCw,
      title: 'MLT Transcoding',
      description:
        'On-the-fly MLT↔MVT transcoding via mlt-core 0.11 native reader. Serve next-gen MapLibre Tiles from existing MVT sources: up to 6x smaller tiles, ~22% faster transcode.',
      category: 'Rendering',
    },
    {
      icon: Database,
      title: 'PostgreSQL / PostGIS',
      description:
        'Serve vector tiles directly from PostGIS tables with optimized spatial queries.',
      category: 'Data formats',
    },
    {
      icon: MapIcon,
      title: 'Cloud Optimized GeoTIFF',
      description:
        'Serve raster tiles from local or remote COG files with on-the-fly reprojection, colormaps, and the resampling you choose. Remote files use HTTP range reads, and pooled handles render tiles in parallel.',
      category: 'Data formats',
    },
    {
      icon: Mountain,
      title: 'DEM Terrain Encoding',
      description:
        'On-the-fly Terrarium & Mapbox-RGB encoding from any GDAL elevation source: about 8× faster than titiler, ready for MapLibre hillshade & 3D terrain.',
      category: 'Rendering',
    },
    {
      icon: MountainSnow,
      title: '3D Terrain & Hillshade',
      description:
        'Drape vector basemaps over elevation for hillshade relief and MapLibre 3D terrain meshes, with no external DEM tile provider required.',
      category: 'Rendering',
    },
    {
      icon: HardDrive,
      title: 'PostgreSQL Out-DB Rasters',
      description:
        'Dynamic VRT/COG tile serving via PostGIS functions with query-based filtering. Rebuilt files are picked up without a restart.',
      category: 'Data formats',
    },
    {
      icon: Layers,
      title: 'Vector & Raster',
      description:
        'Serve vector tiles directly or render them to raster on-the-fly.',
      category: 'Rendering',
    },
    {
      icon: Image,
      title: 'Static Images',
      description:
        'Generate static map images like Mapbox Static API with native MapLibre rendering.',
      category: 'Rendering',
    },
    {
      icon: Server,
      title: 'Self-Hosted',
      description:
        'Run on your own infrastructure. No vendor lock-in, no API keys required.',
      category: 'Deployment',
    },
    {
      icon: Sparkles,
      title: 'Zero-Config Startup',
      description:
        'Point at a directory or file and start serving. Auto-detects PMTiles, MBTiles, styles, and fonts.',
      category: 'Developer experience',
    },
    {
      icon: Terminal,
      title: 'Hot-Reload',
      description:
        'Reload configuration without downtime via SIGHUP or admin API. Zero-request-drop with ArcSwap.',
      category: 'Developer experience',
    },
    {
      icon: Radio,
      title: 'Live Tile Updates',
      description:
        "A WebSocket at /ws tells every open map when a source changes: a rewritten file, a new ETag on a remote archive, or a config reload. The viewer re-fetches only that source's tiles, with no page reload.",
      category: 'Developer experience',
    },
    {
      icon: ChartLine,
      title: 'Analytics Dashboard',
      description:
        'Requests per minute, cache hit rate, p50/p95/p99 latency, per-source tables, a request heatmap and the most requested tiles, in the admin UI. In-memory and bounded; off by default.',
      category: 'Developer experience',
    },
    {
      icon: ScanSearch,
      title: 'inspect CLI',
      description:
        'tileserver-rs inspect prints the layers, zoom range, bounds and tile counts of a PMTiles or MBTiles file, or a remote PMTiles URL, and can decode one tile. Plain text or JSON.',
      category: 'Developer experience',
    },
    {
      icon: Upload,
      title: 'Drag & Drop',
      description:
        'Drop GeoJSON, KML, GPX, CSV, Shapefile, PMTiles, MBTiles, or COG files onto the map for instant visualization with auto-styling.',
      category: 'Developer experience',
    },
    {
      icon: Combine,
      title: 'Composite Tiles',
      description:
        'Merge layers from multiple vector sources into one tile, ad-hoc via URL or named [[composites]] in config. One request, N sources.',
      category: 'Developer experience',
    },
    {
      icon: Funnel,
      title: 'CEL Feature Filters',
      description:
        'Filter the features inside any vector tile with a CEL expression: ?filter= per request, or a per-source preset. Works on PMTiles, MBTiles, MLT and PostGIS.',
      category: 'Developer experience',
    },
    {
      icon: WandSparkles,
      title: 'Style Auto-Generation',
      description:
        'Every vector source is instantly viewable: styles are generated on the fly with deterministic colors when none is authored.',
      category: 'Developer experience',
    },
    {
      icon: Cloud,
      title: 'One-Click Deploy',
      description:
        'Deploy to Railway, Render, DigitalOcean, or Fly.io in minutes. Sample data auto-downloads on first start.',
      category: 'Deployment',
    },
    {
      icon: Package,
      title: 'Docker, Homebrew & Binaries',
      description:
        'Multi-arch Docker images on ghcr.io, a Homebrew tap, and prebuilt Linux/macOS binaries with every release.',
      category: 'Deployment',
    },
    {
      icon: Frame,
      title: 'Embeddable Maps',
      description:
        'Drop any style into an <iframe> with the /embed endpoint: a self-contained MapLibre page, no client code needed.',
      category: 'Developer experience',
    },
    {
      icon: Share2,
      title: 'OpenGraph Images',
      description:
        'Server-rendered social preview images per style via /og: share links that unfurl into real map snapshots.',
      category: 'Developer experience',
    },
    {
      icon: BotMessageSquare,
      title: 'Map AI',
      description:
        'Talk to your maps with a built-in LLM. Runs in your browser via WebGPU by default, or bring your own OpenAI-compatible or Anthropic key.',
      category: 'Intelligence',
    },
    {
      icon: FileSpreadsheet,
      title: 'GeoParquet Source',
      description:
        'Serve vector tiles directly from GeoParquet files: no preprocessing. Point at Overture Maps data and get instant tiles.',
      category: 'Data formats',
    },
    {
      icon: Braces,
      title: 'DuckDB Backend',
      description:
        'Generate tiles from SQL queries against embedded DuckDB. Query GeoParquet, CSV, or any format DuckDB reads: PostGIS power, zero ops.',
      category: 'Data formats',
    },
    {
      icon: FolderSync,
      title: 'SFTP Sources',
      description:
        'Serve PMTiles straight from any SSH/SFTP host: range reads over the wire, no file sync, no object storage required.',
      category: 'Data formats',
    },
    {
      icon: BarChart3,
      title: 'OpenAPI & Analytics',
      description:
        'Interactive OpenAPI spec with Scalar UI. Generate SDKs, import into Postman, or track usage with built-in telemetry.',
      category: 'Developer experience',
    },
    {
      icon: Timer,
      title: 'Configurable Caching',
      description:
        'Per-source cache control headers with configurable max-age, stale-while-revalidate, and CDN-friendly strategies for optimal tile delivery.',
      category: 'Developer experience',
    },
    {
      icon: Activity,
      title: 'Prometheus & OpenTelemetry',
      description:
        'A /metrics endpoint for Prometheus scraping, plus OTLP traces and metrics for Grafana, Jaeger or any OpenTelemetry collector.',
      category: 'Developer experience',
    },
    {
      icon: KeyRound,
      title: 'MCP Admin UI',
      description:
        'Web pages on the private admin listener to list and revoke the OAuth apps and device sessions connected to the MCP server.',
      category: 'Developer experience',
    },
    {
      icon: FileCode2,
      title: 'OGC API Features',
      description:
        'Serve PostGIS tables as OGC-compliant feature collections. CRS reprojection, CQL2 filtering with SQL-injection defence, full CRUD write operations, and JSON Schema introspection. QGIS, ArcGIS, and FME ready.',
      category: 'Data formats',
    },
    {
      icon: Satellite,
      title: 'STAC Catalog Sources',
      description:
        'Point at any STAC API (Element84, Planetary Computer, USGS) and serve COGs as tiles. Static discovery, dynamic per-tile bbox search with pagination, time pinning, and multi-asset mosaic compositing: all without preprocessing.',
      category: 'Data formats',
    },
    {
      icon: Plug,
      title: 'MCP Server',
      description:
        'First Rust tile server with built-in Model Context Protocol on rmcp 3. Wire your deployment into Claude Desktop, Cursor, or claude.ai: 18 tools + 4 prompts spanning introspection, rendering, tile inspection, CQL2 feature queries, and STAC search. OAuth 2.0 DCR for claude.ai Custom Connectors; strict CORS origin allow-listing.',
      category: 'Intelligence',
    },
    {
      icon: MessageSquare,
      title: 'Agentic Map Tools',
      description:
        'The built-in AI drives the map itself: 10 tools callable in natural language, from fly_to and fit_bounds to layer styling, feature queries and style generation.',
      category: 'Intelligence',
    },
  ];

  const CATEGORY_ORDER: FeatureCategory[] = [
    'Data formats',
    'Rendering',
    'Developer experience',
    'Deployment',
    'Intelligence',
  ];

  const featuresByCategory: FeatureGroup[] = CATEGORY_ORDER.map((cat) => ({
    category: cat,
    features: features.filter((f) => f.category === cat),
  }));

  const comparisonColumns: ComparisonColumn[] = [
    'tileserver-rs',
    'martin',
    'tileserver-gl',
    'pg_tileserv',
    'titiler',
  ];

  const comparisonRows: ComparisonRow[] = [
    {
      feature: 'Vector tiles (MVT/PBF)',
      values: {
        'tileserver-rs': '✓',
        martin: '✓',
        'tileserver-gl': '✓',
        pg_tileserv: '✓',
        titiler: '✓',
      },
    },
    {
      feature: 'MLT transcoding',
      values: {
        'tileserver-rs': '✓',
        martin: '✗',
        'tileserver-gl': '✗',
        pg_tileserv: '✗',
        titiler: '✗',
      },
    },
    {
      feature: 'Cached brotli/zstd compression',
      values: {
        'tileserver-rs': '✓',
        martin: '◐',
        'tileserver-gl': '✗',
        pg_tileserv: '✗',
        titiler: '✗',
      },
    },
    {
      feature: 'Raster tiles from COG',
      values: {
        'tileserver-rs': '✓',
        martin: '✗',
        'tileserver-gl': '✗',
        pg_tileserv: '✗',
        titiler: '✓',
      },
    },
    {
      feature: 'Server-side MapLibre rendering',
      values: {
        'tileserver-rs': '✓',
        martin: '✗',
        'tileserver-gl': '✓',
        pg_tileserv: '✗',
        titiler: '✗',
      },
    },
    {
      feature: 'PostGIS-backed tiles',
      values: {
        'tileserver-rs': '✓',
        martin: '✓',
        'tileserver-gl': '✗',
        pg_tileserv: '✓',
        titiler: '✗',
      },
    },
    {
      feature: 'OGC API Features (CRUD)',
      values: {
        'tileserver-rs': '✓',
        martin: '✗',
        'tileserver-gl': '✗',
        pg_tileserv: '◐',
        titiler: '✗',
      },
    },
    {
      feature: 'STAC catalog sources',
      values: {
        'tileserver-rs': '✓',
        martin: '✗',
        'tileserver-gl': '✗',
        pg_tileserv: '✗',
        titiler: '✓',
      },
    },
    {
      feature: 'Browser-local AI',
      values: {
        'tileserver-rs': '✓',
        martin: '✗',
        'tileserver-gl': '✗',
        pg_tileserv: '✗',
        titiler: '✗',
      },
    },
    {
      feature: 'MCP server (stdio + HTTP)',
      values: {
        'tileserver-rs': '✓',
        martin: '✗',
        'tileserver-gl': '✗',
        pg_tileserv: '✗',
        titiler: '✗',
      },
    },
    {
      feature: 'Single binary (no Python deps)',
      values: {
        'tileserver-rs': '✓',
        martin: '✓',
        'tileserver-gl': '✗',
        pg_tileserv: '✓',
        titiler: '✗',
      },
    },
    {
      feature: 'OpenAPI spec built-in',
      values: {
        'tileserver-rs': '✓',
        martin: '✗',
        'tileserver-gl': '✗',
        pg_tileserv: '✗',
        titiler: '✗',
      },
    },
    {
      feature: 'Zero-config startup',
      values: {
        'tileserver-rs': '✓',
        martin: '◐',
        'tileserver-gl': '◐',
        pg_tileserv: '◐',
        titiler: '✗',
      },
    },
    {
      feature: 'Drag-and-drop file serving',
      values: {
        'tileserver-rs': '✓',
        martin: '✗',
        'tileserver-gl': '✗',
        pg_tileserv: '✗',
        titiler: '✗',
      },
    },
    {
      feature: 'Live tile updates (WebSocket)',
      values: {
        'tileserver-rs': '✓',
        martin: '✗',
        'tileserver-gl': '✗',
        pg_tileserv: '✗',
        titiler: '✗',
      },
    },
  ];

  const performanceStats: PerformanceStat[] = [
    {
      icon: Timer,
      value: 5,
      label: 'ms to fill 4×4 viewport',
      detail: '3× faster than tileserver-gl (PMTiles z14)',
    },
    {
      icon: Zap,
      value: 192,
      label: 'Grids/sec at z14',
      detail: 'PMTiles 4×4 viewport load',
    },
    {
      icon: Database,
      value: 4914,
      label: 'PostGIS req/sec at z14',
      detail: '19.8 ms avg, ahead of martin (4,497)',
    },
    {
      icon: Layers,
      value: 87,
      label: 'MB/s PMTiles throughput',
      detail: 'Steady across the city zoom band',
      prefix: '~',
    },
    {
      icon: FileArchive,
      value: 11.2,
      decimals: 1,
      label: '× faster COG tiles vs titiler',
      detail: 'World RGB COG: 864 vs 77 avg req/s',
    },
    {
      icon: RefreshCw,
      value: 22,
      label: '% faster MVT→MLT transcode',
      detail: 'mlt-core 0.11 native reader on z4–z13 tiles',
      prefix: '~',
    },
    {
      icon: Mountain,
      value: 8.4,
      decimals: 1,
      label: '× faster DEM terrain-RGB vs titiler',
      detail: 'Live Terrarium encode: 1,142 vs 136 avg req/s',
    },
    {
      icon: Gauge,
      value: 11342,
      label: 'OGC API Features req/sec',
      detail: 'GeoJSON item pages, 11 ms avg',
    },
  ];

  const aiBenefits: AiBenefit[] = [
    {
      icon: ShieldCheck,
      title: 'Local by Default',
      description:
        'With the built-in WebLLM model every query stays in your browser. Remote providers are opt-in, and the chat shows where prompts are sent.',
    },
    {
      icon: Cpu,
      title: 'WebGPU Powered',
      description:
        'Runs on your GPU via WebLLM. No server to maintain, no API keys to rotate, no monthly AI bills.',
    },
    {
      icon: MessageSquare,
      title: 'Natural Language Control',
      description:
        'Fly to locations, filter layers, query features, and restyle your map: all by chatting in plain English.',
    },
    {
      icon: Puzzle,
      title: '10+ Map Tools',
      description:
        'fly_to, fit_bounds, set_layer_paint, query_rendered_features, spatial_query, and more: all callable by the LLM.',
    },
  ];

  const aiChatExample: AiChatMessage[] = [
    { role: 'user' as const, text: 'Show me all buildings in downtown Tokyo' },
    {
      role: 'assistant' as const,
      text: 'Flying to [139.7670, 35.6812] at zoom 15\n✅ Found 847 building features in viewport\nHighlighting buildings with height > 100m...',
    },
    { role: 'user' as const, text: 'Make parks greener and more visible' },
    {
      role: 'assistant' as const,
      text: '✅ Set park fill-color to #22c55e, opacity to 0.7',
    },
  ];

  const apiEndpoints: ApiEndpointGroup[] = [
    {
      title: 'Vector Tiles',
      endpoints: [
        { method: 'GET', path: '/data/{source}/{z}/{x}/{y}.pbf' },
        { method: 'GET', path: '/data/{source}/{z}/{x}/{y}.mlt' },
        { method: 'GET', path: '/data/{source}.json' },
      ],
    },
    {
      title: 'COG/Raster Tiles',
      endpoints: [
        { method: 'GET', path: '/data/{cog}/{z}/{x}/{y}.png' },
        { method: 'GET', path: '/data/{cog}/{z}/{x}/{y}.webp' },
      ],
    },
    {
      title: 'PostgreSQL Out-DB Rasters',
      endpoints: [
        {
          method: 'GET',
          path: '/data/{source}/{z}/{x}/{y}.png?satellite=...',
        },
      ],
    },
    {
      title: 'Style Rendering',
      endpoints: [
        { method: 'GET', path: '/styles/{style}/{z}/{x}/{y}.png' },
        { method: 'GET', path: '/styles/{style}/{z}/{x}/{y}@2x.png' },
      ],
    },
    {
      title: 'Static Images',
      endpoints: [
        {
          method: 'GET',
          path: '/styles/{style}/static/{lon},{lat},{zoom}/{w}x{h}.png',
        },
      ],
    },
    {
      title: 'Health & Admin',
      endpoints: [
        { method: 'GET', path: '/health' },
        { method: 'GET', path: '/ping' },
        { method: 'POST', path: '/__admin/reload' },
      ],
    },
  ];

  return {
    copied,
    installCommand,
    copyToClipboard,
    features,
    featuresByCategory,
    comparisonColumns,
    comparisonRows,
    aiBenefits,
    aiChatExample,
    performanceStats,
    apiEndpoints,
  };
}
