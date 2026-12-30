import { go, nextStep } from './actions.js'
import { pages } from './frame.js'
import { change, state } from './state.js'

const directions = { ArrowUp: [0, -1], ArrowDown: [0, 1], ArrowLeft: [-1, 0], ArrowRight: [1, 0] }
const padKeys = { 0: 'Enter', 1: 'Escape', 4: 'q', 5: 'e', 9: 'Start', 12: 'ArrowUp', 13: 'ArrowDown', 14: 'ArrowLeft', 15: 'ArrowRight' }
const held = new Map()
let paused = false

/** While keys are being recorded, they must not move the focus as well. */
export function pause(on) {
  paused = on
}

function center(node) {
  const box = node.getBoundingClientRect()
  return [box.x + box.width / 2, box.y + box.height / 2]
}

function move([dx, dy]) {
  const scope = document.querySelector('dialog[open], .sheet') ?? document
  const nodes = [...scope.querySelectorAll('button:enabled:not([tabindex]), select')]
  const current = document.activeElement
  if (!nodes.includes(current)) return (scope.querySelector('.main, .tab[aria-current]') ?? nodes[0])?.focus()
  const [x, y] = center(current)
  let best
  for (const node of nodes) {
    const [nx, ny] = center(node)
    const ahead = (nx - x) * dx + (ny - y) * dy
    const aside = Math.abs((nx - x) * dy) + Math.abs((ny - y) * dx)
    const distance = ahead + aside * 2.5
    if (node !== current && ahead > 4 && (!best || distance < best.distance)) best = { node, distance }
  }
  best?.node.focus({ focusVisible: true })
  best?.node.scrollIntoView({ block: 'nearest' })
}

function press(key) {
  if (directions[key]) return move(directions[key]), true
  if (document.querySelector('dialog[open]')) return false
  if (key === 'Escape') return state.keys ? change({ keys: false }) : state.sheet ? change({ sheet: null }) : go('home'), true
  if (key === 'q' || key === 'e') {
    go(pages[(pages.indexOf(state.page) + (key === 'e' ? 1 : 3)) % pages.length])
    return true
  }
  const step = nextStep()
  if (key === 'Start' && step.isPlay && !state.job) return step.run(), true
  return false
}

function readPads(now) {
  requestAnimationFrame(readPads)
  if (paused || !document.hasFocus()) return
  for (const pad of navigator.getGamepads()) {
    for (const [index, key] of Object.entries(padKeys)) {
      const id = `${pad?.index}:${index}`
      if (!pad?.buttons[index]?.pressed) {
        held.delete(id)
        continue
      }
      const since = held.get(id)
      const repeats = directions[key] && since && now > since
      if (since && !repeats) continue
      held.set(id, now + (since ? 110 : 420))
      if (key === 'Enter') document.activeElement.click()
      else if (key === 'Escape' && document.querySelector('dialog[open]')) document.querySelector('dialog').close()
      else press(key)
    }
  }
}

export function startNavigation() {
  addEventListener('keydown', event => {
    if (paused || event.ctrlKey || event.altKey || event.metaKey) return
    const key = event.key.length === 1 ? event.key.toLowerCase() : event.key
    if (document.activeElement.tagName === 'SELECT' && key.startsWith('Arrow')) return
    if (press(key)) event.preventDefault()
  })
  requestAnimationFrame(readPads)
}
