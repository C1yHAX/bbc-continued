import { updateLauncher } from '../actions.js'
import { call, update } from '../backend.js'
import { h } from '../dom.js'
import { getLanguage, languages, setLanguage, t } from '../i18n.js'
import { button, row, toggle } from '../parts.js'
import { change, host, state } from '../state.js'

function select(label, options, value, run) {
  return h('select', { 'aria-label': label, 'data-id': label, onchange: event => run(event.target.value) },
    Object.entries(options).map(([id, text]) => h('option', { value: id, selected: id === value }, text)))
}

export default function settings() {
  const { version, update: newer, autoUpdate } = state.status
  const current = host()
  const choose = code => {
    setLanguage(code)
    change({})
  }
  const starts = Object.fromEntries((current?.starts ?? []).map(name => [name, name]))
  return h('div', { class: 'content' },
    h('h1', {}, t('page.settings')),
    h('div', { class: 'columns' },
      h('section', { class: 'panel' },
        row(t('language'), '', select(t('language'), languages, getLanguage(), choose)),
        row(t('auto_update'), t('auto_update.text'), toggle(autoUpdate, on => update('set_auto_update', { on }), t('auto_update'))),
        current?.starts.length > 1
          && row(t('start'), t('start.text'), select(t('start'), starts, current.start, name => update('set_start', { name }))),
        row(`${t('launcher')} ${version}`, newer ? t('launcher.new', { version: newer }) : t('launcher.current'),
          newer && button(t('update'), updateLauncher, { kind: 'main', id: 'update-launcher' }))),
      h('section', { class: 'panel' },
        h('h2', {}, t('about')),
        row(t('about.team'), t('about.team.text'), h('div', { class: 'buttons' },
          button('GitHub', () => call('open', { place: 'github' }), { symbol: 'open' }),
          button('GitLab', () => call('open', { place: 'gitlab' }), { symbol: 'open' }))),
        row(t('about.origin'), t('about.origin.text')))))
}
