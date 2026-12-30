import { call, read, update, work } from './backend.js'
import { t } from './i18n.js'
import { confirm, toast } from './overlay.js'
import { change, host, state } from './state.js'

export function go(page) {
  change({ page, sheet: null, keys: false })
}

export const pickFolder = () => update('pick_folder', { title: t('folder.pick') })

const showInstalled = () => toast(host().asks ? t('asks.text', host()) : t('install.done'))

export async function install() {
  if (!await work('install')) return
  change({ catalog: await read('catalog'), online: true })
  showInstalled()
}

export async function installFile() {
  const run = async trusted => {
    const answer = await work('install_file', { title: t('install.pick'), trusted }, call)
    if (answer?.result === 'done' && await update('status')) showInstalled()
    return answer
  }
  const answer = await run(null)
  const question = { unknown: 'install.unknown', unchecked: 'install.unchecked' }[answer?.result]
  if (question && await confirm(t(question), t(`${question}.text`), t('install.anyway'))) await run(answer.path)
}

export async function remove() {
  if (await confirm(t('remove'), t('remove.text'), t('remove.yes')) && await work('remove')) toast(t('remove.done'))
}

export async function updateLauncher() {
  await work('update_launcher', {}, call)
  change({ skipLauncher: true })
}

export async function play() {
  const { direct } = host()
  change({ starting: true })
  const started = await update('play')
  if (started) toast(t(direct ? 'play.started' : 'home.opened'))
  setTimeout(() => change({ starting: false }), !started ? 0 : direct ? 20000 : 5000)
}

export async function patch(name, apply) {
  const question = apply ? 'patch.apply' : 'patch.undo'
  if (!host().game && !await update('pick_game', { title: t('game.pick') })) return
  if (!host().game || !await confirm(t(question), t(`${question}.text`), t(question))) return
  if (await work(apply ? 'apply_patch' : 'undo_patch', { patch: name })) toast(t(`${question}.done`))
}

/** The one thing to do next, and `play` if the game can be started as well. */
export function nextStep() {
  const current = host()
  if (!current) return { name: 'folder', button: t('folder.short'), run: pickFolder }
  if (current.running) return { name: 'running', button: t('running') }
  if (state.starting) return { name: current.direct ? 'starting' : 'opened', button: t('play') }
  const { state: installed } = current.installed
  const canPlay = installed !== 'missing' && play
  if (state.status.update && !state.skipLauncher) return { name: 'launcher', button: t('update'), run: updateLauncher, play: canPlay }
  if (installed === 'ready') return { name: installed, button: t('play'), run: play, play }
  const label = { damaged: 'repair', older: 'update', outdated: 'update' }[installed] ?? 'install'
  return { name: installed, button: t(label), run: install, play: canPlay }
}
