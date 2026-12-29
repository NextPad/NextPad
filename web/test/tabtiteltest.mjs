// Browser-Tab zeigt den Pad-Titel (erste nicht leere Zeile), auch nach Änderungen anderer; Druckansicht ebenso
// node test/tabtiteltest.mjs <basis-url>
import { chromium } from 'playwright'
const base = process.argv[2] || 'http://127.0.0.1:5093'
let pass = 0, fail = 0
const check = (n, ok, x = '') => { ok ? pass++ : fail++; console.log(`${ok ? 'ok  ' : 'FAIL'} ${n}${ok ? '' : ' ' + x}`) }
const b = await chromium.launch()
const ctx = await b.newContext({ locale: 'de-DE' })
const a = await ctx.newPage(), c = await ctx.newPage()
const name = `tabtitel-${Date.now().toString(36)}`
await a.goto(`${base}/open?padname=${name}`); await a.waitForSelector('.ProseMirror')
const url = a.url()
check('leeres Pad: NextPad', (await a.title()) === 'NextPad', await a.title())

await a.click('.ProseMirror'); await a.keyboard.press('Enter'); await a.keyboard.type('Protokoll Teamsitzung')
await a.waitForFunction(() => document.title.startsWith('Protokoll'), null, { timeout: 3000 }).catch(() => {})
check('eigene Eingabe, Leerzeile davor übersprungen', (await a.title()) === 'Protokoll Teamsitzung · NextPad', await a.title())

await c.goto(url); await c.waitForSelector('.ProseMirror')
await c.waitForFunction(() => document.title.startsWith('Protokoll'), null, { timeout: 3000 }).catch(() => {})
check('zweiter Tab nach dem Laden', (await c.title()) === 'Protokoll Teamsitzung · NextPad', await c.title())

await a.keyboard.type(' & Plan')
await c.waitForFunction(() => document.title.includes('Plan'), null, { timeout: 3000 }).catch(() => {})
check('Änderung von anderen kommt im Tab an', (await c.title()) === 'Protokoll Teamsitzung & Plan · NextPad', await c.title())

const druck = await ctx.newPage()
await druck.addInitScript(() => { window.print = () => {} })
await a.waitForTimeout(800)
await druck.goto(`${url}/export/print`)
check('Druckansicht trägt den Titel', (await druck.title()) === 'Protokoll Teamsitzung & Plan', await druck.title())

await a.keyboard.press('Control+a'); await a.keyboard.press('Delete')
await c.waitForFunction(() => document.title === 'NextPad', null, { timeout: 3000 }).catch(() => {})
check('geleertes Pad: wieder NextPad', (await c.title()) === 'NextPad', await c.title())

// Tab und Druckansicht folgen derselben Regel, auch bei Listen, Formatierung und Umbruch in der ersten Zeile
const tippe = async (p, ...schritte) => { for (const s of schritte) await (s.taste ? p.keyboard.press(s.taste) : p.keyboard.type(s)) }
const faelle = [
  ['Liste', 'Milch', ['- Milch', { taste: 'Enter' }, 'Brot']],
  ['Fettdruck', 'Fetter Titel', [{ taste: 'Control+b' }, 'Fetter Titel']],
  ['Umbruch', 'Eins', ['Eins', { taste: 'Shift+Enter' }, 'Zwei']],
  ['Sonderzeichen', 'A </title> & <b>B', ['A </title> & <b>B']],
]
await Promise.all(faelle.map(async ([fall, soll, schritte], i) => {
  const f = await b.newContext({ locale: 'de-DE' }), p = await f.newPage(), d = await f.newPage()
  await d.addInitScript(() => { window.print = () => {} })
  await p.goto(`${base}/open?padname=${name}-${i}`); await p.waitForSelector('.ProseMirror'); await p.waitForTimeout(400)
  await p.click('.ProseMirror'); await tippe(p, ...schritte); await p.waitForTimeout(800)
  await d.goto(`${p.url()}/export/print`)
  const ist = [await p.title(), await d.title()]
  check(`${fall}: Tab und Druckansicht gleich`, ist[0] === `${soll} · NextPad` && ist[1] === soll, ist.join(' | '))
}))
await b.close()
console.log(`\n${pass} ok, ${fail} fehlgeschlagen`); process.exit(fail ? 1 : 0)
