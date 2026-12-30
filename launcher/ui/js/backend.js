import { change, state } from './state.js'
import { t } from './i18n.js'
import { toast } from './overlay.js'

const { invoke } = window.__TAURI__.core

export const { listen } = window.__TAURI__.event
export const appWindow = window.__TAURI__.window.getCurrentWindow()
export const read = invoke

let problem = null

/** Runs a command and shows its error. The result is undefined if it failed. */
export async function call(command, values) {
  try {
    return (await invoke(command, values)) ?? null
  } catch (error) {
    problem = String(error)
    toast(t(problem), true)
  }
}

/** For commands that answer with the new status. */
export async function update(command, values) {
  const status = await call(command, values)
  if (status) change({ status })
  return !!status
}

/** For commands that take a while. */
export async function work(command, values, run = update) {
  if (state.job) return false
  problem = null
  change({ job: { stage: 'start', done: 0, total: 0 }, problem })
  const result = await run(command, values)
  change({ job: null, problem })
  return result
}
