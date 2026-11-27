// UI of the plugin. The page of every entity is drawn from the model by `./generated/entities.ts` (`mosaikit-plugin gen`);
// this file is yours: `gen` writes it once and never again. Change how a page looks in `./custom.ts`.

import '@mosaikit/plugin-api/style.css'
import { connect, errText, type Msk } from '@mosaikit/plugin-api'
import { ENTITIES, mountEntity } from './generated/entities.ts'
import { overrides } from './custom.ts'

const app = document.getElementById('app')!

function mount(msk: Msk) {
  // the page of the navigation that is open is an entity (`msk.at`); with one entity there is no navigation
  const name = (ENTITIES.find((e) => e.name === msk.at) ?? ENTITIES[0]).name
  let off: () => void = () => {}
  let drawn = 0
  const open = async () => {
    const mine = ++drawn
    off()
    const handle = await mountEntity(app, msk, name, overrides)
    if (mine === drawn) off = handle
    else handle()
  }
  const draw = () => void open().catch((e) => (app.textContent = errText(e)))
  draw()
  // the texts of the manifest follow the host by themselves; the generated ones need the page drawn again
  msk.onContext(draw)
}

connect()
  .then(mount)
  .catch((e) => {
    app.textContent = errText(e)
  })
