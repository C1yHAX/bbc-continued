import { install as installMods, installFile, pickFolder, remove } from '../actions.js'
import { call } from '../backend.js'
import { h, icon } from '../dom.js'
import { t } from '../i18n.js'
import { button, foundRow, row, upToDate } from '../parts.js'
import { host, nameOf, state } from '../state.js'

const buttons = (...items) => h('div', { class: 'buttons' }, items)

function folderPanel() {
  const current = host()
  const others = state.found.filter(found => found.folder !== current?.folder)
  return h('section', { class: 'panel' },
    h('h2', {}, t('folder.title')),
    current
      ? row(nameOf(current), h('span', { class: 'path' }, current.folder), buttons(
          button(t('open'), () => call('open', { place: 'folder' }), { symbol: 'folder' }),
          button(t('folder.change'), pickFolder)))
      : row(t('folder.none'), t('folder.text'), button(t('folder.choose'), pickFolder, { kind: 'main' })),
    others.map(foundRow))
}

function packagePanel() {
  const { name, asks, installed, vise } = host()
  const isReady = installed.state === 'ready'
  const values = { version: state.catalog.version, installed: installed.version }
  const label = { missing: 'install', foreign: 'install', older: 'update', damaged: 'repair', outdated: 'update', ready: 'reinstall' }[installed.state]
  return h('section', { class: 'panel' },
    h('h2', {}, 'BBC Continued'),
    row(t(`install.${installed.state}`, values), isReady ? upToDate('install.ready.text') : t(`install.${installed.state}.text`, values), buttons(
      button(t(label), installMods, { kind: isReady ? '' : 'main', id: 'install-now' }))),
    asks && row(t('asks.title', { name }), t('asks.text', { name })),
    vise && row(t('vise.title'), t('vise.text'), h('i', { class: 'lamp on' })),
    row(t('install.file'), t('install.file.text'), button(t('install.choose'), installFile)),
    ['damaged', 'outdated', 'ready'].includes(installed.state) && row(t('remove'), t('remove.help'), button(t('remove.yes'), remove, { kind: 'danger' })))
}

export default function install() {
  return h('div', { class: 'content' },
    h('h1', {}, t('page.install')),
    state.online === false && h('p', { class: 'note' }, icon('warning'), t('error.offline')),
    h('div', { class: 'columns' }, folderPanel(), host() && packagePanel()))
}
