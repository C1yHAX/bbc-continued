import { update } from './backend.js'
import { h, icon } from './dom.js'
import { pick, t } from './i18n.js'
import { change, isMain, isOn, nameOf, state } from './state.js'

/** Nobody knows whether something is up to date before the servers have answered. */
export const upToDate = text => t({ null: 'updates.checking', false: 'updates.offline' }[state.online] ?? text)

export function button(label, run, { kind = '', symbol, id, disabled } = {}) {
  return h('button', { class: `button ${kind}`, onclick: run, disabled: disabled || !!state.job, 'data-id': id ?? label },
    symbol && icon(symbol, 18), label)
}

export function toggle(on, run, label, disabled = false) {
  return h('button', {
    class: 'toggle', role: 'switch', 'aria-checked': String(on), 'aria-label': label, 'data-id': label,
    disabled: disabled || !!state.job, onclick: () => run(!on),
  })
}

export function row(title, text, control, kind = '') {
  return h('div', { class: `row ${kind}` }, h('div', {}, h('h3', {}, title), text && h('p', {}, text)), control)
}

export function foundRow(found) {
  const { folder } = found
  return row(nameOf(found), h('span', { class: 'path' }, folder),
    button(t('folder.use'), () => update('use_folder', { folder }), { id: folder }))
}

const flip = item => on => update('set_switch', { key: item.key, on })
const isIdle = item => !isMain(item) && !item.needs.some(isOn)

export function switchRow(item) {
  const label = pick(item.label)
  return row(label, pick(item.help), toggle(isOn(item.key), flip(item), label), `${isMain(item) ? '' : 'child'} ${isIdle(item) ? 'off' : ''}`)
}

/** The large buttons at the bottom of the start page. */
export function quickSwitch(item) {
  const on = isOn(item.key)
  return h('button', {
    class: `quick ${on && !isIdle(item) ? '' : 'off'}`, role: 'switch', 'aria-checked': String(on), title: pick(item.help),
    'data-id': item.key, disabled: !!state.job, onclick: () => flip(item)(!on),
  }, h('i', { class: `lamp ${on ? 'on' : ''}` }), h('strong', {}, pick(item.label)))
}

export function quickFolder(found) {
  const { folder } = found
  return h('button', { class: 'quick', 'data-id': folder, title: folder, onclick: () => update('use_folder', { folder }) },
    h('strong', {}, nameOf(found)), h('small', {}, folder))
}

export function sheet(id, title, tag, ...content) {
  return h('aside', { class: 'sheet', 'data-id': `sheet-${id}` },
    h('div', { class: 'sheet-head' },
      h('h2', {}, title),
      tag && h('span', { class: 'tag' }, tag),
      h('button', { class: 'square', 'aria-label': t('window.close'), 'data-id': 'close', onclick: () => change({ sheet: null }) }, icon('close'))),
    content)
}
