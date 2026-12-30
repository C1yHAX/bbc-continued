import { nextStep } from '../actions.js'
import { call } from '../backend.js'
import { h, icon } from '../dom.js'
import { pick, t } from '../i18n.js'
import { button, quickFolder, quickSwitch, sheet, upToDate } from '../parts.js'
import { change, host, isActive, nameOf, state } from '../state.js'

const favourites = ['classic_mode.free_combat', 'classic_mode.steal_any_car', 'classic_mode.steal_armored', 'first_person.enabled']

const switches = () => state.catalog.mods.flatMap(mod => mod.switches)
const chip = text => h('span', { class: 'chip' }, text)

function hostChip(current) {
  if (!current.launcher) return chip(nameOf(current))
  return h('button', {
    class: 'chip', 'data-id': 'host', title: t('host.launcher', current), onclick: () => call('open_host_launcher'),
  }, nameOf(current), icon('open', 14))
}

function chips(current) {
  const active = state.catalog.mods.filter(isActive).length
  return h('div', { class: 'chips' },
    current && [hostChip(current), current.vise && chip('VISE'), chip(t('home.active', { count: active }))],
    h('button', { class: 'chip accent', 'data-id': 'news', onclick: () => change({ sheet: 'news' }) }, t('home.news', { version: state.catalog.version })))
}

function explanation({ name }) {
  if (state.problem) return t(state.problem)
  if (state.job) return t('stage.text')
  if (name === 'ready') return upToDate('home.ready.text')
  if (!host() && state.found.length) return t('home.folder.found')
  return t(`home.${name}.text`, { version: state.catalog.version, installed: host()?.installed.version, launcher: state.status.update })
}

export default function home() {
  const step = nextStep()
  const current = host()
  const { version, news } = state.catalog
  return h('div', { class: 'home' },
    chips(current),
    h('h1', {}, state.job ? t(`stage.${state.job.stage}`) : t(`home.${step.name}`)),
    h('p', {}, explanation(step)),
    !state.job && step.play && step.play !== step.run && button(t(`play.${step.button === t('update') ? 'anyway' : 'still'}`), step.play, { id: 'play-anyway' }),
    h('div', { class: 'dock' }, current
      ? switches().filter(item => favourites.includes(item.key)).map(quickSwitch)
      : state.found.slice(0, 4).map(quickFolder)),
    state.sheet === 'news' && sheet('news', t('home.news', { version }), null, h('ul', { class: 'news' }, news.map(item => h('li', {}, pick(item))))))
}
