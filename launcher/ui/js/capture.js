import { pause } from './navigate.js'

const modifiers = { Alt: 'Alt', Control: 'Ctrl', Shift: 'Shift' }
const mouse = ['LMB', 'MMB', 'RMB', 'Mouse4', 'Mouse5']
const pad = ['A', 'B', 'X', 'Y', 'LB', 'RB', 'LT', 'RT', 'Back', 'Start', 'L3', 'R3', 'DpadUp', 'DpadDown', 'DpadLeft', 'DpadRight']
const names = {
  Backspace: 'Backspace', Tab: 'Tab', Enter: 'Enter', NumpadEnter: 'Enter', Space: 'Space',
  Insert: 'Insert', Delete: 'Delete', Home: 'Home', End: 'End', PageUp: 'PageUp', PageDown: 'PageDown',
  ArrowLeft: 'Left', ArrowUp: 'Up', ArrowRight: 'Right', ArrowDown: 'Down',
  NumpadDivide: 'NumpadDiv', NumpadMultiply: 'NumpadMul', NumpadAdd: 'NumpadAdd', NumpadSubtract: 'NumpadSub', NumpadDecimal: 'NumpadDec',
  BracketLeft: 'LeftBracket', BracketRight: 'RightBracket', Equal: 'Plus', Minus: 'Minus', Semicolon: 'Semicolon',
  Quote: 'Quote', Comma: 'Comma', Period: 'Period', Slash: 'Slash', Backslash: 'Backslash', Backquote: 'Tilde',
}

let stop = () => {}

export const stopCapture = () => stop()

function keyName(code) {
  if (/^(F\d{1,2}|Numpad\d)$/.test(code)) return code
  return names[code] ?? code.match(/^(?:Key|Digit)(.)$/)?.[1]
}

function record(finish, start) {
  stop()
  const listeners = new AbortController()
  pause(true)
  stop = () => {
    stop = () => {}
    listeners.abort()
    setTimeout(() => pause(false), 250)
    finish(null)
  }
  const done = bind => {
    const answer = finish
    finish = () => answer(bind)
    stop()
  }
  start(listeners.signal, done)
}

/** Waits for a key, a mouse button or the wheel, each optionally with Alt, Ctrl or Shift. Escape cancels. */
export const captureKey = () => new Promise(resolve => record(resolve, (signal, done) => {
  const options = { signal, capture: true, passive: false }
  let modifier
  const full = name => (modifier ? `${modifier}+${name}` : name)
  const take = event => {
    event.preventDefault()
    event.stopImmediatePropagation()
  }
  addEventListener('keydown', event => {
    take(event)
    if (event.key === 'Escape') return stop()
    if (modifiers[event.key]) modifier = modifiers[event.key]
    else if (keyName(event.code)) done(full(keyName(event.code)))
  }, options)
  addEventListener('keyup', event => {
    take(event)
    if (modifier && modifiers[event.key] === modifier) done(modifier)
  }, options)
  addEventListener('mousedown', event => {
    if (event.button === 0 && !modifier) return stop()
    take(event)
    done(full(mouse[event.button]))
  }, options)
  addEventListener('wheel', event => {
    take(event)
    done(full(event.deltaY < 0 ? 'WheelUp' : 'WheelDown'))
  }, options)
  addEventListener('contextmenu', take, options)
}))

/** Waits for one controller button or for a second one while the first is held. */
export const capturePad = () => new Promise(resolve => record(resolve, (signal, done) => {
  const pressed = () => {
    const found = new Set()
    for (const device of navigator.getGamepads()) {
      device?.buttons.forEach((button, index) => {
        if (pad[index] && (button.pressed || button.value > 0.45)) found.add(pad[index])
      })
    }
    return found
  }
  const old = pressed()
  let first
  const watch = () => {
    if (signal.aborted) return
    const now = pressed()
    for (const name of old) if (!now.has(name)) old.delete(name)
    const second = [...now].find(name => !old.has(name) && name !== first)
    if (first && second) return done(`${first}+${second}`)
    if (first && !now.has(first)) return done(first)
    first ??= second
    requestAnimationFrame(watch)
  }
  watch()
  addEventListener('keydown', event => event.key === 'Escape' && stop(), { signal, capture: true })
  addEventListener('mousedown', () => stop(), { signal, capture: true })
}))
