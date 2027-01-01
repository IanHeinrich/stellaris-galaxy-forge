import { copyFileSync, existsSync, mkdirSync, readdirSync, readFileSync } from 'node:fs'
import path from 'node:path'
import { fileURLToPath } from 'node:url'
import { defineConfig, type DefaultTheme, type HeadConfig } from 'vitepress'
import { renderForSearch, searchOptions } from './search.mjs'

const repo = 'https://github.com/IanHeinrich/stellaris-galaxy-forge'
const base = '/stellaris-galaxy-forge/'
const siteUrl = `https://ianheinrich.github.io${base}`

const productName = 'Stellaris Galaxy Forge'
const outDir = fileURLToPath(new URL('./dist/', import.meta.url))

// Search engines show a page's images only when the image itself names the
// tool, so each page shares its first screenshot and the sitemap lists them all.
type PageImage = { url: string; caption: string }

// Each screenshot is also published at images/<its path under guide/images>,
// so a link survives a retake and a URL built from the Markdown source works.
const imagesDir = fileURLToPath(new URL('../images/', import.meta.url))
const stablePaths = new Map(
  readdirSync(imagesDir, { recursive: true, encoding: 'utf8' })
    .filter((file) => file.endsWith('.png'))
    .map((file) => [path.basename(file), file.replaceAll('\\', '/')])
)

function stableImageUrl(src: string): string {
  const hashed = new RegExp(`^${base}assets/(.+)\\.[\\w-]{8}(\\.png)$`).exec(src)
  const file = hashed && stablePaths.get(hashed[1] + hashed[2])
  return file ? `${base}images/${file}` : src
}

function imagesIn(html: string): PageImage[] {
  return [...html.matchAll(/<img\b[^>]*>/g)].flatMap(([tag]) => {
    const found = /\ssrc="([^"]+)"/.exec(tag)?.[1]
    const src = found && stableImageUrl(found)
    if (!src || !src.startsWith(base) || src.endsWith('app-icon.png')) return []
    const alt = /\salt="([^"]*)"/.exec(tag)?.[1] ?? ''
    return [{ url: `https://ianheinrich.github.io${src}`, caption: alt }]
  })
}

function builtPageImages(url: string): PageImage[] {
  const file = path.join(outDir, url === '' || url.endsWith('/') ? `${url}index.html` : `${url}.html`)
  return existsSync(file) ? imagesIn(readFileSync(file, 'utf8')) : []
}

function pageHead(relativePath: string, title: string, description: string, content: string): HeadConfig[] {
  const pageUrl = siteUrl + relativePath.replace(/(^|\/)index\.md$/, '$1').replace(/\.md$/, '')
  const image = imagesIn(content)[0] ?? {
    url: `${siteUrl}galaxy.png`,
    caption: `${productName} showing a whole galaxy with empire territories`
  }
  const head: HeadConfig[] = [
    ['link', { rel: 'canonical', href: pageUrl }],
    ['meta', { property: 'og:url', content: pageUrl }],
    ['meta', { property: 'og:title', content: title }],
    ['meta', { property: 'og:description', content: description }],
    ['meta', { property: 'og:image', content: image.url }],
    ['meta', { property: 'og:image:alt', content: image.caption }]
  ]
  if (relativePath === 'index.md') {
    head.push(['script', { type: 'application/ld+json' }, JSON.stringify(softwareApplication)])
  }
  return head
}

const softwareApplication = {
  '@context': 'https://schema.org',
  '@type': 'SoftwareApplication',
  name: productName,
  description: 'A desktop editor for Stellaris saves and galaxy scenarios.',
  applicationCategory: 'UtilitiesApplication',
  operatingSystem: 'Windows',
  url: siteUrl,
  downloadUrl: `${repo}/releases/latest`,
  sameAs: [repo, 'https://steamcommunity.com/sharedfiles/filedetails/?id=3805578137'],
  image: `${siteUrl}galaxy.png`,
  screenshot: `${siteUrl}galaxy.png`,
  offers: { '@type': 'Offer', price: '0', priceCurrency: 'USD' }
}

const version = readFileSync(new URL('../../VERSION', import.meta.url), 'utf8')
  .trim()
  .split('.')
  .slice(0, 2)
  .join('.')

const sidebar: DefaultTheme.SidebarItem[] = [
  {
    text: 'Get started',
    items: [
      { text: 'Install and update', link: '/start/install-and-update' },
      { text: 'Your first edit', link: '/start/first-edit' },
      { text: 'The window', link: '/start/the-window' },
      { text: 'Open a save or scenario', link: '/start/open' },
      { text: 'Game data and mods', link: '/start/game-data' }
    ]
  },
  {
    text: 'Find your way',
    items: [
      { text: 'Move around the map', link: '/map/navigate' },
      { text: 'Search', link: '/map/search' },
      { text: 'Layers', link: '/map/layers' }
    ]
  },
  {
    text: 'Edit the map',
    items: [
      { text: 'Select and move systems', link: '/edit/select-and-move' },
      { text: 'Hyperlanes', link: '/edit/hyperlanes' },
      { text: 'Add and delete systems', link: '/edit/add-systems' },
      { text: 'My systems', link: '/edit/my-systems' },
      { text: 'Brushes and symmetry', link: '/edit/brushes' },
      { text: 'Draw shapes of systems', link: '/edit/shapes' },
      { text: 'System heights', link: '/edit/heights' },
      { text: 'Nebulae', link: '/edit/nebulae' },
      { text: 'Stars', link: '/edit/stars' },
      { text: 'Empires and the L-Gate', link: '/edit/empires' },
      { text: 'Technologies and research', link: '/edit/technologies' },
      { text: 'Precursors', link: '/edit/precursors' },
      { text: 'Surveys and map knowledge', link: '/edit/surveys' },
      { text: 'Game setup and difficulty', link: '/edit/game-setup' },
      { text: 'Flags and precursor regions', link: '/edit/flags' },
      { text: 'Wormholes', link: '/edit/wormholes' }
    ]
  },
  {
    text: 'Inside a system',
    items: [
      { text: 'System view', link: '/system/system-view' },
      { text: 'Arrange planets and moons', link: '/system/arrange-planets' },
      { text: 'Copy and move planets', link: '/system/copy-and-move-planets' },
      { text: 'Planet pages', link: '/system/planet-pages' },
      { text: 'Deposits and modifiers', link: '/system/deposits-and-modifiers' },
      { text: 'Edit several planets at once', link: '/system/edit-several-planets' },
      { text: 'Asteroid belts and the inner radius', link: '/system/belts' },
      { text: 'Colonies and deleting planets', link: '/system/colonies' },
      { text: 'Megastructures', link: '/system/megastructures' },
      { text: 'Ambient objects', link: '/system/ambient-objects' },
      { text: 'System modifiers', link: '/system/system-modifiers' }
    ]
  },
  {
    text: 'Build a galaxy',
    items: [
      { text: 'What a scenario is', link: '/scenario/what-is-a-scenario' },
      { text: 'Make a scenario', link: '/scenario/make-a-scenario' },
      { text: 'Paint a Galaxy', link: '/scenario/paint-a-galaxy' },
      { text: 'Spawn points', link: '/scenario/spawn-points' },
      { text: 'Initializers', link: '/scenario/initializers' },
      {
        text: 'Fallen empires, marauders and L-Gates',
        link: '/scenario/fallen-empires-marauders-lgates'
      },
      { text: 'Prepare for a new game', link: '/scenario/prepare' },
      { text: 'Export and play', link: '/scenario/play' },
      { text: 'For mod authors', link: '/scenario/for-mod-authors' }
    ]
  },
  {
    text: 'Save and avoid problems',
    items: [
      { text: 'Save, back up and restore', link: '/safety/saving' },
      { text: 'Steam Cloud', link: '/safety/steam-cloud' },
      { text: 'Undo and the Changes tab', link: '/safety/undo' },
      { text: 'Issues', link: '/safety/issues' },
      { text: 'Go back to your campaign', link: '/safety/back-to-campaign' }
    ]
  },
  {
    text: 'Reference',
    items: [
      { text: 'FAQ', link: '/reference/faq' },
      { text: 'Troubleshooting', link: '/reference/troubleshooting' },
      { text: 'Report a bug', link: '/reference/report-a-bug' },
      { text: 'Glossary', link: '/reference/glossary' },
      { text: 'Keyboard shortcuts', link: '/reference/keys' },
      { text: 'Supported game versions', link: '/reference/versions' },
      { text: 'Command line', link: '/reference/command-line' },
      { text: 'Roadmap', link: '/reference/roadmap' }
    ]
  }
].map((group) => ({ ...group, collapsed: false }))

export default defineConfig({
  title: 'Galaxy Forge guide',
  description:
    'How to use Stellaris Galaxy Forge to edit Stellaris saves and build galaxy scenarios.',
  lang: 'en-GB',
  base,
  cleanUrls: true,
  lastUpdated: true,
  ignoreDeadLinks: false,
  srcExclude: ['scripts/**', '**/README.md', 'images/SHOTS.md'],

  titleTemplate: `:title · ${productName} guide`,

  head: [
    ['link', { rel: 'icon', type: 'image/png', href: `${base}app-icon.png` }],
    ['meta', { property: 'og:type', content: 'website' }],
    ['meta', { property: 'og:site_name', content: `${productName} guide` }],
    ['meta', { name: 'twitter:card', content: 'summary_large_image' }]
  ],

  transformHead: ({ pageData, title, description, content }) => pageHead(pageData.relativePath, title, description, content),

  sitemap: {
    hostname: siteUrl,
    transformItems: (items) => items.map((item) => ({ ...item, img: builtPageImages(item.url) }))
  },

  transformHtml: (html) => html.replace(/(<img\b[^>]*\ssrc=")([^"]+)"/g, (_, start, src) => `${start}${stableImageUrl(src)}"`),

  buildEnd: () => {
    for (const file of stablePaths.values()) {
      const target = path.join(outDir, 'images', file)
      mkdirSync(path.dirname(target), { recursive: true })
      copyFileSync(path.join(imagesDir, file), target)
    }
  },

  themeConfig: {
    logo: '/app-icon.png',

    nav: [
      { text: 'Download', link: '/start/install-and-update' },
      { text: 'Roadmap', link: '/reference/roadmap' },
      { text: 'Report a bug', link: '/reference/report-a-bug' },
      { text: 'Workshop', link: 'https://steamcommunity.com/sharedfiles/filedetails/?id=3805578137' },
      { component: 'GuideVersion', props: { text: `Guide for ${version}` } }
    ],

    sidebar,

    outline: { level: [2, 3], label: 'On this page' },

    docFooter: { prev: 'Previous page', next: 'Next page' },

    editLink: {
      pattern: `${repo}/blob/main/guide/:path`,
      text: 'Suggest a change to this page'
    },

    lastUpdated: { text: 'Last updated' },

    socialLinks: [{ icon: 'github', link: repo }],

    footer: {
      message: 'Stellaris is a Paradox Interactive title. Galaxy Forge is not affiliated with or endorsed by Paradox.',
      copyright: 'MIT licence'
    },

    search: {
      provider: 'local',
      options: {
        detailedView: true,
        miniSearch: { searchOptions },
        _render: renderForSearch
      }
    }
  }
})
