const shapes = {
  open: '<path d="M14 4h6v6M20 4l-9 9M18 14v5a1 1 0 0 1-1 1H5a1 1 0 0 1-1-1V7a1 1 0 0 1 1-1h5"/>',
  folder: '<path d="M3 18V6a1 1 0 0 1 1-1h5l2 3h9a1 1 0 0 1 1 1v9a1 1 0 0 1-1 1H4a1 1 0 0 1-1-1z"/>',
  back: '<path d="M19 12H5m6-6-6 6 6 6"/>',
  warning: '<path d="M12 4 2.5 20h19zM12 10v4.5m0 2.5v.1"/>',
  minimize: '<path d="M6 12h12"/>',
  maximize: '<path d="M7 7h10v10H7z"/>',
  close: '<path d="m7 7 10 10M17 7 7 17"/>',
  'classic-mode': '<circle cx="12" cy="12" r="7.5"/><path d="M12 2.5v5m0 9v5M2.5 12h5m9 0h5"/>',
  'first-person': '<path d="M2.5 12S6 5.5 12 5.5 21.5 12 21.5 12 18 18.5 12 18.5 2.5 12 2.5 12z"/><circle cx="12" cy="12" r="2.8"/>',
  chainsaw: '<path d="M3 9.5h6v7H3zM9 11h9.5a2 2 0 0 1 0 4H9M5 9.5V6h4M12 11V9.5m3 1.5V9.5m3 1.5V9.5M12 15v1.5m3-1.5v1.5m3-1.5v1.5"/>',
  'custom-radio': '<path d="M4 9h16v10H4zM6.5 9 17 4.5"/><circle cx="9" cy="14" r="2.3"/><path d="M14 12.5h3m-3 3h3"/>',
  'undress-wardrobe': '<path d="M8.5 4 3 7l2 4 2-1v10h10V10l2 1 2-4-5.5-3a3.5 3.5 0 0 1-7 0z"/>',
  'car-wardrobe': '<path d="M3 16v-3.5l2-1L7.5 7h7l3.5 4 3 1.5V16h-2M9.5 16h5M3 16h1.5"/><circle cx="7" cy="16.5" r="2"/><circle cx="17" cy="16.5" r="2"/>',
  'salon-plus': '<circle cx="6.5" cy="7" r="2.5"/><circle cx="6.5" cy="17" r="2.5"/><path d="M8.5 8.5 20 17M8.5 15.5 20 7"/>',
  'lucia-emotes': '<circle cx="13" cy="4.5" r="1.8"/><path d="m7 9 5-1.5 3 3 4-1.5M12 7.5 11 14l4 2.5V21M11 14l-4 5.5"/>',
  'vi-body': '<circle cx="12" cy="5" r="2.2"/><path d="M7 9.5h10M12 9.5V15m0 0-3 6m3-6 3 6M4.5 6.5 7 9.5m12.5-3L17 9.5"/>',
  intimacy: '<path d="M12 20S3.5 15 3.5 9.2A4.3 4.3 0 0 1 12 7.5a4.3 4.3 0 0 1 8.5 1.7C20.5 15 12 20 12 20z"/>',
}

export function icon(name, size = 20) {
  const holder = document.createElement('span')
  holder.innerHTML = `<svg width="${size}" height="${size}" viewBox="0 0 24 24" fill="none" stroke="currentColor"
    stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">${shapes[name]}</svg>`
  return holder.firstChild
}

export function h(tag, attributes = {}, ...children) {
  const node = document.createElement(tag)
  for (const [name, value] of Object.entries(attributes)) {
    if (name.startsWith('on')) node[name] = value
    else if (value === true) node.setAttribute(name, '')
    else if (value !== false && value != null) node.setAttribute(name, value)
  }
  node.append(...children.flat(Infinity).filter(child => child != null && child !== false))
  return node
}

/** Turns the children of one node into those of another. */
export function patch(old, fresh) {
  const next = [...fresh.childNodes]
  const count = old.childNodes.length
  for (let index = count - 1; index >= next.length; index--) old.childNodes[index].remove()
  next.forEach((node, index) => {
    if (index >= count) old.append(node)
    else patchNode(old.childNodes[index], node)
  })
}

/** Changes only what is different, so that focus, scroll position and transitions survive. */
export function patchNode(old, fresh) {
  if (old.nodeName !== fresh.nodeName || old.dataset?.id !== fresh.dataset?.id) return old.replaceWith(fresh)
  if (old.nodeType === Node.TEXT_NODE) {
    if (old.data !== fresh.data) old.data = fresh.data
    return
  }
  for (const name of old.getAttributeNames()) if (!fresh.hasAttribute(name)) old.removeAttribute(name)
  for (const name of fresh.getAttributeNames()) {
    const value = fresh.getAttribute(name)
    if (old.getAttribute(name) !== value) old.setAttribute(name, value)
  }
  old.onclick = fresh.onclick
  old.onchange = fresh.onchange
  patch(old, fresh)
  if (old.nodeName === 'SELECT') old.value = fresh.value
}
