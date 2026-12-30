import { nextStep } from '../actions.js'
import { call } from '../backend.js'
import { h, icon } from '../dom.js'
import { pick, t } from '../i18n.js'
import { quickFolder, quickSwitch, sheet } from '../parts.js'
import { change, host, isOn, nameOf, state } from '../state.js'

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
  const active = state.catalog.mods.filter(mod => mod.switches.some(item => isOn(item.key) && !item.needs)).length
  return h('div', { class: 'chips' },
    current && [hostChip(current), current.vise && chip('VISE'), chip(t('home.active', { count: active }))],
    h('button', { class: 'chip accent', 'data-id': 'news', onclick: () => change({ sheet: 'news' }) }, t('home.news', { version: state.catalog.version })))
}

export default function home() {
  const { name } = nextStep()
  const current = host()
  const { version, news } = state.catalog
  const text = !current && state.found.length ? 'home.folder.found' : `home.${name}.text`
  return h('div', { class: 'home' },
    chips(current),
    h('h1', {}, state.job ? t(`stage.${state.job.stage}`) : t(`home.${name}`)),
    h('p', {}, t(text, { version })),
    h('div', { class: 'dock' }, current
      ? switches().filter(item => favourites.includes(item.key)).map(quickSwitch)
      : state.found.slice(0, 4).map(quickFolder)),
    state.sheet === 'news' && sheet('news', t('home.news', { version }), null, h('ul', { class: 'news' }, news.map(item => h('li', {}, pick(item))))))
}
