// The shell served at `/app/` (a landing page holds `/`) carries a `<base href="<app_url>/">`, so a link
// that is only a hash (`href="#/t/dev"`) would resolve against the base and lead to `/#/t/dev`, the
// landing. A plain click on such a link sets the hash of the current page instead.

export function handleHashLinkClick(ev: MouseEvent, loc: Location = window.location): void {
  if (ev.defaultPrevented || ev.button !== 0 || ev.metaKey || ev.ctrlKey || ev.shiftKey || ev.altKey) return
  const a = (ev.target as Element | null)?.closest?.('a')
  if (!a) return
  const href = a.getAttribute('href')
  if (!href || href.length < 2 || !href.startsWith('#')) return
  if (a.target && a.target !== '_self') return
  ev.preventDefault()
  if (loc.hash === href) return
  loc.hash = href
}

export function watchHashLinks(): void {
  document.addEventListener('click', (ev) => handleHashLinkClick(ev))
}
