import { h } from './dom.js'
import { t } from './i18n.js'

const dialog = document.getElementById('dialog')
const message = document.getElementById('toast')
let timer

export function toast(text, bad = false) {
  message.textContent = text
  message.className = bad ? 'bad' : ''
  message.hidden = false
  clearTimeout(timer)
  timer = setTimeout(() => { message.hidden = true }, bad ? 7000 : 3500)
}

export function confirm(title, text, yes) {
  return new Promise(resolve => {
    dialog.returnValue = ''
    dialog.replaceChildren(
      h('h2', {}, title),
      h('p', {}, text),
      h('div', {},
        h('button', { class: 'button plain', onclick: () => dialog.close() }, t('cancel')),
        h('button', { class: 'button main', autofocus: true, onclick: () => dialog.close('yes') }, yes)),
    )
    dialog.onclose = () => resolve(dialog.returnValue === 'yes')
    dialog.showModal()
  })
}
