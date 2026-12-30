import de from './texts/de.js'
import en from './texts/en.js'
import zh from './texts/zh.js'

const texts = { en, de, zh }

export const languages = { en: 'English', de: 'Deutsch', zh: '简体中文' }

let language = [localStorage.getItem('language'), ...navigator.languages.map(code => code.slice(0, 2)), 'en']
  .find(code => code in texts)

export const getLanguage = () => language

export function setLanguage(code) {
  language = code
  localStorage.setItem('language', code)
}

export function t(key, values = {}) {
  const text = texts[language][key] ?? en[key] ?? key
  return text.replace(/\{(\w+)\}/g, (_, name) => values[name])
}

/** Chooses from a text that carries all its languages. */
export const pick = text => text[language] ?? text.en
