import { update } from '../backend.js'
import { captureKey, capturePad } from '../capture.js'
import { h } from '../dom.js'
import { t } from '../i18n.js'
import { confirm } from '../overlay.js'
import { button, row } from '../parts.js'
import { change, host } from '../state.js'

const presets = { default: 'keys.default', tkl: 'keys.compact', vodka_safe: 'keys.vodka', vodka_tkl: 'keys.vodka_compact' }
const padPresets = { standard: 'keys.standard', swapped: 'keys.swapped' }
const same = { kb_move_mod: 'move_mod', pad_reset_pos: 'nudge_reset' }

const name = action => t(`key.${same[action] ?? action.replace(/^pad_/, '')}`)

function chooser(value, options, label) {
  const choose = async ({ target }) => {
    const name = target.value
    if (value === 'custom' && !await confirm(t('keys.replace'), t('keys.replace.text'), t('keys.replace.yes'))) {
      target.selectedIndex = 0
      return
    }
    await update('use_key_preset', { name })
  }
  return h('select', { onchange: choose, 'aria-label': label, 'data-id': label },
    value === 'custom' && h('option', { selected: true, disabled: true }, t('keys.custom')),
    Object.entries(options).map(([id, text]) => h('option', { value: id, selected: id === value }, t(text))))
}

function bindRow(action, bind, capture) {
  const record = async event => {
    const target = event.currentTarget
    target.classList.add('waiting')
    target.textContent = t('keys.press')
    const pressed = await capture()
    if (!pressed || !await update('set_key', { action, bind: pressed })) change({})
  }
  const off = bind === 'None'
  return row(name(action), '', h('div', { class: 'buttons' },
    !off && button(t('keys.clear'), () => update('set_key', { action, bind: 'None' }), { kind: 'plain', id: `clear-${action}` }),
    h('button', { class: 'button keybind', 'data-id': action, onclick: record }, off ? t('keys.none') : bind)))
}

export default function keys() {
  const binds = host().keybinds
  const list = (title, entries, capture, control) => h('section', { class: 'panel keys' },
    row(title, '', control),
    Object.keys(entries).sort((a, b) => order.indexOf(a) - order.indexOf(b)).map(action => bindRow(action, entries[action], capture)))
  return h('div', { class: 'content' },
    h('div', { class: 'page-head' }, h('h1', {}, t('keys.title')), button(t('back'), () => change({ keys: false }), { symbol: 'back' })),
    h('p', {}, t('keys.help')),
    h('div', { class: 'columns' },
      list(t('keys.keyboard'), binds.keys, captureKey, chooser(binds.preset, presets, t('keys.keyboard'))),
      list(t('keys.controller'), binds.pad, capturePad, chooser(binds.pad_preset, padPresets, t('keys.controller')))))
}

const order = [
  'open_modal', 'quick_start', 'end_scene', 'spend_time', 'send_home', 'next_stage', 'prev_stage', 'next_pack', 'prev_pack',
  'speed_up', 'speed_down', 'cycle_camera', 'cycle_outfit', 'move_mod', 'cam_yaw_left', 'cam_yaw_right', 'cam_pitch_up',
  'cam_pitch_down', 'cam_zoom_in', 'cam_zoom_out', 'erect_up', 'erect_down', 'nudge_target', 'nudge_left', 'nudge_right',
  'nudge_forward', 'nudge_back', 'nudge_up', 'nudge_down', 'nudge_rot_left', 'nudge_rot_right', 'nudge_reset', 'reset_pos',
].flatMap(action => [action, `kb_${action}`, `pad_${action}`])
