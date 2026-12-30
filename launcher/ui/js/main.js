import { listen, read } from './backend.js'
import { h, patch, patchNode } from './dom.js'
import { startButton, status, top } from './frame.js'
import { getLanguage } from './i18n.js'
import { startNavigation } from './navigate.js'
import home from './pages/home.js'
import install from './pages/install.js'
import mods from './pages/mods.js'
import settings from './pages/settings.js'
import { change, onChange, state } from './state.js'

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

async function reload() {
  if (!state.job) change({ status: await read('status') })
}

async function goOnline() {
  try {
    change({ status: await read('refresh'), catalog: await read('catalog'), online: true })
  } catch {
    change({ online: false })
  }
}

async function start() {
  onChange(render)
  startNavigation()
  addEventListener('contextmenu', event => event.preventDefault())
  listen('progress', ({ payload }) => state.job && change({ job: payload }))
  listen('focus', ({ payload }) => payload && reload())
  setInterval(() => state.status?.host?.running && reload(), 4000)
  change({ catalog: await read('catalog'), status: await read('status') })
  goOnline()
  change({ found: await read('discover') })
  if (!state.status.host && state.found.length === 1) {
    change({ status: await read('use_folder', { folder: state.found[0].folder }) })
  }
}

start()
