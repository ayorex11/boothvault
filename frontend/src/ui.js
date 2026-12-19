import { reactive } from 'vue'

export const ui = reactive({ toast: null })
let timer
/** Show a message at the bottom of the screen. Optional link (e.g. a transaction). */
export function notify(text, { type = 'info', link = '', sticky = false } = {}) {
  clearTimeout(timer)
  ui.toast = { text, type, link }
  if (!sticky) timer = setTimeout(() => { ui.toast = null }, 9000)
}
export const clearToast = () => { ui.toast = null }
