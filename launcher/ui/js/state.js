export const state = {
  page: 'home',
  sheet: null,
  keys: false,
  catalog: null,
  status: null,
  found: [],
  job: null,
  problem: null,
  starting: false,
  skipLauncher: false,
  /** null until the servers have answered. */
  online: null,
}

let render = () => {}
let queued = false

export function onChange(callback) {
  render = callback
}

export function change(values) {
  Object.assign(state, values)
  if (queued) return
  queued = true
  queueMicrotask(() => {
    queued = false
    render()
  })
}

export const host = () => state.status?.host
export const nameOf = ({ name, version }) => [name, version].filter(Boolean).join(' ')

export function isOn(key) {
  const saved = host()?.switches[key]
  return saved ?? state.catalog.mods.flatMap(mod => mod.switches).find(item => item.key === key)?.on ?? false
}

/** Other switches only have an effect while one of those they need is on. */
export const isMain = item => !item.needs?.length

/** A mod is on if its file is loaded and one of its main switches is on. */
export function isActive(mod) {
  return !!host()?.loaded[mod.id] && mod.switches.some(item => isMain(item) && isOn(item.key))
}
