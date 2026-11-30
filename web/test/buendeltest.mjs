// Editor mit altem Bündel nach einem Update: Der Server schließt mit 4409, der Editor hält an und bittet um Neuladen.
// node test/buendeltest.mjs <basis-url>
import { chromium } from 'playwright'
const base = process.argv[2] || 'http://127.0.0.1:5093'
let pass = 0, fail = 0
const check = (n, ok, x = '') => { ok ? pass++ : fail++; console.log(`${ok ? 'ok  ' : 'FAIL'} ${n}${ok ? '' : ' ' + x}`) }
const b = await chromium.launch()
const errs = []
async function person (locale = 'de-DE') {
  const p = await (await b.newContext({ locale })).newPage()
  p.on('pageerror', e => errs.push(e.message.slice(0, 150)))
  return p
}
const bereit = async p => { await p.waitForSelector('.ProseMirror'); await p.waitForFunction(() => document.querySelector('#statusbar .ok') !== null) }
const hatText = (p, t) => p.waitForFunction(t => document.querySelector('.ProseMirror')?.textContent.includes(t), t, { timeout: 8000 }).then(() => true, () => false)
// Wie nach einem Neustart mit neuem Bündel: Die Verbindung reißt ab, der Editor meldet sich mit seinem alten Stand wieder an.
const veralten = p => p.evaluate(() => { const pr = window.nextpad.provider; pr.params.v = 'alt'; pr.ws.close() })

const neu = await person()
await neu.goto(`${base}/new`); await bereit(neu)
const padUrl = neu.url()
await neu.click('.ProseMirror'); await neu.keyboard.type('vor dem Update')
const alt = await person()
await alt.goto(padUrl); await bereit(alt)
check('beide Fenster schreiben zusammen', await hatText(alt, 'vor dem Update') && !(await alt.isVisible('#bundle-hinweis')))

await veralten(alt)
const hinweis = await alt.waitForSelector('#bundle-hinweis', { timeout: 8000 }).then(() => true, () => false)
check('altes Bündel: Hinweis erscheint', hinweis)
check('Hinweis nennt das Update und bietet „Neu laden“', (await alt.textContent('#bundle-hinweis p').catch(() => '')).startsWith('NextPad wurde aktualisiert') && await alt.isVisible('#bundle-hinweis button:has-text("Neu laden")'))
check('Hinweis ist eine Meldung für Vorleseprogramme', await alt.getAttribute('#bundle-hinweis', 'role').catch(() => '') === 'alert')
check('Schreibfläche nimmt nichts mehr an', await alt.getAttribute('.ProseMirror', 'contenteditable') === 'false')
check('der Text bleibt zum Kopieren stehen', await hatText(alt, 'vor dem Update'))
await alt.click('.ProseMirror'); await alt.keyboard.type(' ALTES-FENSTER')
await alt.waitForTimeout(3000)
check('das alte Fenster verbindet sich nicht neu', await alt.evaluate(() => { const pr = window.nextpad.provider; return !pr.shouldConnect && !pr.wsconnected }))
check('nichts aus dem alten Fenster kommt im Pad an', !(await neu.textContent('.ProseMirror')).includes('ALTES-FENSTER'))
await neu.click('.ProseMirror'); await neu.keyboard.press('End'); await neu.keyboard.type(' und danach')
check('das neue Fenster schreibt weiter', (await neu.textContent('.ProseMirror')).includes('und danach') && await neu.evaluate(() => window.nextpad.provider.wsconnected))

await alt.click('#bundle-hinweis button')
await bereit(alt)
check('nach dem Neuladen geht es weiter', await hatText(alt, 'und danach') && !(await alt.isVisible('#bundle-hinweis')) && await alt.getAttribute('.ProseMirror', 'contenteditable') === 'true')

// Ein Editor aus der Zeit vor dieser Prüfung nennt keinen Stand. Der Server lehnt ihn genauso ab.
const ohne = await neu.evaluate(() => new Promise(res => {
  const w = new WebSocket(`${location.origin.replace('http', 'ws')}${location.pathname.replace(/\/p\/.*$/, '')}/ws/${location.pathname.split('/p/')[1]}`)
  w.onclose = e => res(e.code); setTimeout(() => res('zeit'), 5000)
}))
check('Verbindung ohne Bündelstand: Schließcode 4409', ohne === 4409, String(ohne))

const en = await person('en-GB')
await en.goto(padUrl); await bereit(en)
await veralten(en)
await en.waitForSelector('#bundle-hinweis', { timeout: 8000 }).catch(() => {})
check('Hinweis englisch', (await en.textContent('#bundle-hinweis p').catch(() => '')).startsWith('NextPad has been updated') && await en.isVisible('#bundle-hinweis button:has-text("Reload")'))

check('keine Fehler auf der Seite', errs.length === 0, errs.join(' | '))
await b.close()
console.log(`${pass} ok, ${fail} fehlgeschlagen`)
process.exit(fail ? 1 : 0)
