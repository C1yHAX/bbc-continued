import { go, nextStep } from './actions.js'
import { appWindow } from './backend.js'
import { h, icon } from './dom.js'
import { t } from './i18n.js'
import { host, nameOf, state } from './state.js'

export const pages = ['home', 'mods', 'install', 'settings']

export function top() {
  const control = name => h('button', { class: name, tabindex: -1, 'aria-label': t(`window.${name}`), onclick: () => windowActions[name]() }, icon(name, 18))
  const notice = { install: host() && host().installed.state !== 'ready', settings: state.status.update }
  const tab = page => h('button', {
    class: `tab ${notice[page] ? 'notice' : ''}`, 'data-id': page, 'aria-current': state.page === page && 'page', onclick: () => go(page),
  }, t(`page.${page}`))
  return h('div', {},
    h('img', { class: 'logo', src: 'art/logo.webp', alt: 'BBC Continued', draggable: 'false' }),
    h('nav', {}, h('kbd', {}, 'Q'), pages.map(tab), h('kbd', {}, 'E')),
    h('div', { class: 'window-buttons' }, control('minimize'), control('maximize'), control('close')))
}

const windowActions = {
  minimize: () => appWindow.minimize(),
  maximize: () => appWindow.toggleMaximize(),
  close: () => appWindow.close(),
}

const width = text => [...text].reduce((sum, char) => sum + (char > '\u2e80' ? 2.3 : 1), 0)

let task = null
let since = -Infinity

/** The task can change right before a click, which was then meant for the old one. */
function guarded(run) {
  if (run !== task && task) since = performance.now()
  task = run
  return run && (() => performance.now() - since > 800 && run())
}

export function startButton() {
  const { job } = state
  const step = nextStep()
  const progress = job?.total ? job.done / job.total : 0
  const label = !job ? step.button : job.total ? `${Math.floor(progress * 100)} %` : '…'
  return h('button', {
    id: 'start', class: job && 'busy', disabled: !!job || !step.run, onclick: guarded(step.run),
    style: `--letters: ${width(label)}; --progress: ${progress}`,
  }, h('strong', {}, label), !job && step.run && h('i', { class: 'arrow' }))
}

export function status() {
  const current = host()
  return h('div', {},
    h('strong', {}, state.job ? t(`stage.${state.job.stage}`) : t(`home.${nextStep().name}`)),
    h('span', {}, current ? [nameOf(current), current.vise && 'VISE'].filter(Boolean).join(' · ') : t('folder.none')))
}
