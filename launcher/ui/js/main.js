import { install as installMods } from './actions.js'
import { listen, read } from './backend.js'
import { h, patch, patchNode } from './dom.js'
import { startButton, status, top } from './frame.js'
import { getLanguage } from './i18n.js'
import { startNavigation } from './navigate.js'
import home from './pages/home.js'
import install from './pages/install.js'
import mods from './pages/mods.js'
import settings from './pages/settings.js'
import { change, host, onChange, state } from './state.js'

const views = { home, mods, install, settings }
const slot = id => document.getElementById(id)
let shown

function render() {
  if (!state.status) return
  const view = [state.page, state.keys].join()
  const page = slot('page')
  document.documentElement.lang = getLanguage()
  document.body.dataset.page = state.page
  patch(slot('top'), top())
  patch(slot('status'), status())
  patchNode(slot('start'), startButton())
  if (view === shown) {
    page.classList.remove('enter')
    return patch(page, h('main', {}, views[state.page]()))
  }
  shown = view
  page.replaceChildren(views[state.page]())
  page.classList.add('enter')
  page.scrollTop = 0
}

let checked = 0

async function reload() {
  if (state.job) return
  change({ status: await read('status'), problem: null, skipLauncher: false })
  if (Date.now() - checked > (state.online === false ? 0.3 : 30) * 60000) goOnline()
}

async function goOnline() {
  checked = Date.now()
  try {
    change({ status: await read('refresh'), catalog: await read('catalog'), online: true })
  } catch {
    change({ online: false })
  }
}

/** Everything grows with the window, so that it looks the same when maximized. */
function fit() {
  document.documentElement.style.zoom = Math.max(1, Math.min(innerWidth / 1160, innerHeight / 740))
}

async function start() {
  onChange(render)
  startNavigation()
  addEventListener('resize', fit)
  fit()
  addEventListener('contextmenu', event => event.preventDefault())
  listen('progress', ({ payload }) => state.job && change({ job: payload }))
  listen('focus', ({ payload }) => payload && reload())
  setInterval(() => (state.starting || host()?.running) && reload(), 4000)
  change({ catalog: await read('catalog'), status: await read('status') })
  const checking = goOnline()
  change({ found: await read('discover') })
  if (!state.status.host && state.found.length === 1) {
    change({ status: await read('use_folder', { folder: state.found[0].folder }) })
  }
  await checking
  const current = host()
  if (state.status.updateOnStart && current?.installed.state === 'outdated' && !current.running && !state.starting) installMods()
}

start()
