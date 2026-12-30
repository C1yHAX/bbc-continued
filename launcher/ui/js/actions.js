import { call, update, work } from './backend.js'
import { t } from './i18n.js'
import { confirm, toast } from './overlay.js'
import { change, host, state } from './state.js'

export function go(page) {
  change({ page, sheet: null, keys: false })
}

export const pickFolder = () => update('pick_folder', { title: t('folder.pick') })

const showInstalled = () => toast(host().asks ? t('asks.text', host()) : t('install.done'))

export async function install() {
  if (await work('install')) showInstalled()
}

export async function installFile() {
  const run = async trusted => {
    const answer = await work('install_file', { title: t('install.pick'), trusted }, call)
    if (answer?.result === 'done' && await update('status')) showInstalled()
    return answer
  }
  const answer = await run(null)
  if (answer?.result === 'unknown' && await confirm(t('install.unknown'), t('install.unknown.text'), t('install.anyway'))) {
    await run(answer.path)
  }
}

export async function remove() {
  if (await confirm(t('remove'), t('remove.text'), t('remove.yes')) && await work('remove')) toast(t('remove.done'))
}

export async function updateLauncher() {
  await work('update_launcher', {}, call)
}

export async function play() {
  if (host().installed.state === 'outdated' && state.status.autoUpdate) await work('install')
  if (!await update('play')) return
  toast(t('play.started'))
}

export async function patch(name, apply) {
  const question = apply ? 'patch.apply' : 'patch.undo'
  if (!host().game && !await update('pick_game', { title: t('game.pick') })) return
  if (!host().game || !await confirm(t(question), t(`${question}.text`), t(question))) return
  if (await work(apply ? 'apply_patch' : 'undo_patch', { patch: name })) toast(t(`${question}.done`))
}

/** The one thing to do next. */
export function nextStep() {
  const current = host()
  if (!current) return { name: 'folder', button: t('folder.short'), run: pickFolder }
  if (current.running) return { name: 'running', button: t('running') }
  const { state: installed } = current.installed
  if (installed === 'ready' || installed === 'outdated') {
    return { name: installed, button: t('play'), run: play, isPlay: true }
  }
  const label = { damaged: 'repair', older: 'update' }[installed] ?? 'install'
  return { name: installed, button: t(label), run: install }
}
