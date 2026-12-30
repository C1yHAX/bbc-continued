import { patch } from '../actions.js'
import { call, update } from '../backend.js'
import { h, icon } from '../dom.js'
import { pick, t } from '../i18n.js'
import { button, row, sheet, switchRow, toggle } from '../parts.js'
import { change, host, isOn, state } from '../state.js'
import keys from './keys.js'

const open = place => () => call('open', { place })

const extras = {
  'custom-radio': () => [
    row(t('radio.title'), t('radio.text'), h('div', { class: 'buttons' },
      button(t('radio.edit'), open('radio-editor')), button(t('folder'), open('radio'), { symbol: 'folder' }))),
  ],
  'vi-body': () => [
    row(t('presets.title'), t('presets.text'), h('div', { class: 'buttons' },
      button(t('presets.edit'), open('preset-installer')), button(t('folder'), open('presets'), { symbol: 'folder' }))),
  ],
  'undress-wardrobe': () => [patchRow('skin')],
  intimacy: () => [
    row(t('keys.title'), t('keys.text'), button(t('keys.open'), () => change({ keys: true }))),
    patchRow('phone'),
    patchRow('skin'),
  ],
}

function patchRow(name) {
  const { state: found, backup } = host()[name]
  const control = found === 'patched'
    ? button(t('patch.undo'), () => patch(name, false), { id: `patch-${name}`, disabled: !backup })
    : button(t('patch.apply'), () => patch(name, true), { id: `patch-${name}`, disabled: found === 'unknown' })
  return row(t(`patch.${name}`), t(`patch.${name}.${found === 'unknown' ? 'unknown' : 'text'}`), control)
}

function isActive(mod) {
  return host()?.plugins[mod.id] !== false && mod.switches.some(item => !item.needs && isOn(item.key))
}

function tile(mod) {
  const open = state.sheet === mod.id
  return h('button', { class: 'tile', 'data-id': mod.id, 'aria-current': open && 'true', onclick: () => change({ sheet: open ? null : mod.id }) },
    icon(mod.id, 34), h('i', { class: `lamp ${isActive(mod) ? 'on' : ''}` }),
    h('strong', {}, mod.name),
    h('small', {}, [t(`tag.${mod.tag}`), t(isActive(mod) ? 'mods.on' : 'mods.off')].join(' · ')))
}

function details(mod) {
  const loaded = host()?.plugins[mod.id]
  const setLoaded = on => update('set_plugin', { id: mod.id, on })
  return sheet(mod.id, mod.name, mod.adult ? '18+' : t(`tag.${mod.tag}`),
    h('p', {}, pick(mod.description)),
    host()
      ? h('div', {},
          loaded !== undefined && row(t('mods.load'), t('mods.load.text'), toggle(loaded, setLoaded, t('mods.load'))),
          loaded !== false && [mod.switches.map(switchRow), extras[mod.id]?.()])
      : h('p', { class: 'note' }, icon('warning'), t('error.no_folder')))
}

export default function mods() {
  if (state.keys && host()) return keys()
  const open = state.catalog.mods.find(mod => mod.id === state.sheet)
  return h('div', { class: 'content' },
    h('h1', {}, t('page.mods')),
    host()?.running && h('p', { class: 'note' }, icon('warning'), t('mods.running')),
    h('div', { class: 'wall' }, state.catalog.mods.map(tile)),
    open && details(open))
}
