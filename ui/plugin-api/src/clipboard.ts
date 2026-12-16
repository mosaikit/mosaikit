// Copy a text to the clipboard also on a page served over plain HTTP: `navigator.clipboard` exists only in secure
// contexts (HTTPS, localhost), so there it falls back to a hidden textarea and `document.execCommand('copy')`.

/** Copy `text`; rejects when the browser refuses. */
export async function copyText(text: string): Promise<void> {
  if (typeof navigator !== 'undefined' && navigator.clipboard?.writeText) {
    await navigator.clipboard.writeText(text)
    return
  }
  const ta = document.createElement('textarea')
  ta.value = text
  ta.setAttribute('readonly', '')
  ta.style.cssText = 'position:fixed;top:0;left:0;opacity:0;pointer-events:none'
  document.body.appendChild(ta)
  const prev = document.activeElement as HTMLElement | null
  ta.select()
  try {
    if (!document.execCommand('copy')) throw new Error('copy refused')
  } finally {
    ta.remove()
    prev?.focus?.()
  }
}
