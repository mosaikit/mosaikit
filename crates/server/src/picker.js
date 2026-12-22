// <mosaikit-tenant-picker>: lets a person find the organization to sign in to. Served at /picker.js for the
// landing page of a product ([brand] landing). No dependencies; it asks the same server (relative addresses).
//
//   <script src="picker.js"></script>
//   <mosaikit-tenant-picker app="app/" label="Organization" placeholder="Name of your organization"></mosaikit-tenant-picker>
//
// Attributes: app (address of the shell, default "app/"), label, placeholder, button, empty (text when nothing is
// found). The listed organizations (as the product allows: all, only those that chose it, or none) are shown as
// links; the field finds an organization by its exact name or address, also when it is not listed.
class MosaikitTenantPicker extends HTMLElement {
  connectedCallback() {
    if (this.shadowRoot) return
    const root = this.attachShadow({ mode: 'open' })
    const app = this.getAttribute('app') || 'app/'
    const text = (k, d) => this.getAttribute(k) || d
    root.innerHTML = `
      <style>
        :host { display: block; font: inherit; color: inherit }
        form { display: flex; gap: 8px; flex-wrap: wrap }
        label { flex-basis: 100%; font-weight: 600 }
        input { flex: 1 1 14rem; padding: 10px 12px; border: 1px solid currentColor; border-radius: 8px; font: inherit; background: transparent; color: inherit }
        button { padding: 10px 16px; border: 0; border-radius: 8px; font: inherit; font-weight: 600; cursor: pointer; background: var(--acc, #0b57d0); color: #fff }
        ul { list-style: none; padding: 0; margin: 12px 0 0; display: grid; gap: 6px }
        a { display: block; padding: 10px 12px; border: 1px solid currentColor; border-radius: 8px; color: inherit; text-decoration: none }
        a:hover, a:focus-visible { outline: 2px solid var(--acc, #0b57d0); outline-offset: 1px }
        p { margin: 10px 0 0; opacity: .75 }
      </style>
      <form part="form">
        <label for="q"></label>
        <input id="q" name="q" type="text" autocomplete="organization" spellcheck="false" />
        <button type="submit"></button>
      </form>
      <p id="msg" role="status" aria-live="polite" hidden></p>
      <ul id="list"></ul>`
    const q = root.getElementById('q')
    root.querySelector('label').textContent = text('label', 'Organization')
    q.placeholder = text('placeholder', 'Name of your organization')
    root.querySelector('button').textContent = text('button', 'Continue')
    const list = root.getElementById('list')
    const msg = root.getElementById('msg')
    const show = (tenants) => {
      list.replaceChildren(
        ...tenants.map((t) => {
          const li = document.createElement('li')
          const a = document.createElement('a')
          a.href = `${app}#/t/${encodeURIComponent(t.slug)}`
          a.textContent = t.name
          li.append(a)
          return li
        }),
      )
    }
    const say = (s) => {
      msg.textContent = s
      msg.hidden = !s
    }
    fetch('api/auth/tenants')
      .then((r) => (r.ok ? r.json() : []))
      .then((t) => show(Array.isArray(t) ? t : []))
      .catch(() => {})
    root.querySelector('form').addEventListener('submit', async (e) => {
      e.preventDefault()
      const v = q.value.trim()
      if (!v) return
      say('')
      try {
        const r = await fetch('api/auth/tenants/find?q=' + encodeURIComponent(v))
        if (r.status === 429) return say(text('slow', 'Too many attempts: try again in a minute.'))
        const found = r.ok ? await r.json() : []
        if (!found.length) return say(text('empty', 'No organization with this name.'))
        window.location.href = `${app}#/t/${encodeURIComponent(found[0].slug)}`
      } catch {
        say(text('error', 'The server does not answer: try again.'))
      }
    })
  }
}
if (!customElements.get('mosaikit-tenant-picker')) customElements.define('mosaikit-tenant-picker', MosaikitTenantPicker)
