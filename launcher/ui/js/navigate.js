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

const isList = node => node.tagName === 'SELECT'

/** An open list cannot be moved through with a controller, so each press takes the next entry. */
function activate(node) {
  if (!isList(node)) return node.click()
  node.selectedIndex = (node.selectedIndex + 1) % node.length
  node.dispatchEvent(new Event('change'))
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
  if (key === 'Start' && step.play && !state.job) return step.play(), true
  return false
}

function readPads(now) {
  requestAnimationFrame(readPads)
  const isActive = !paused && document.hasFocus()
  for (const pad of navigator.getGamepads()) {
    for (const [index, key] of Object.entries(padKeys)) {
      const id = `${pad?.index}:${index}`
      if (!pad?.buttons[index]?.pressed) {
        held.delete(id)
        continue
      }
      if (!isActive) {
        held.set(id, Infinity)
        continue
      }
      const since = held.get(id)
      const repeats = directions[key] && since && now > since
      if (since && !repeats) continue
      held.set(id, now + (since ? 110 : 420))
      if (key === 'Enter') activate(document.activeElement)
      else if (key === 'Escape' && document.querySelector('dialog[open]')) document.querySelector('dialog').close()
      else press(key)
    }
  }
}

/** The second half of a double click must not hit what the first one has brought up. */
function ignoreDoubleClicks() {
  let last
  addEventListener('click', event => {
    const id = event.target.closest('[data-id]')?.dataset.id
    if (event.detail > 1 && id !== last) event.stopImmediatePropagation()
    last = id
  }, true)
}

export function startNavigation() {
  ignoreDoubleClicks()
  addEventListener('keydown', event => {
    if (paused || event.ctrlKey || event.altKey || event.metaKey) return
    const key = event.key.length === 1 ? event.key.toLowerCase() : event.key
    if (isList(document.activeElement)) {
      if (document.activeElement.matches(':open')) return
      if (key === 'Enter') document.activeElement.showPicker()
    }
    if (press(key)) event.preventDefault()
  })
  requestAnimationFrame(readPads)
}
