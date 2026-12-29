// Leseposition: Ansichtsknöpfe (Autorenfarben, Inhalt ein/aus und schließen, Dunkel, Zeitleiste, Export)
// springen nicht zum Cursor, auch nicht auf Android und iOS. Bearbeitungsknöpfe (fett) zeigen die Stelle
// der Änderung weiterhin. Auch im Nur-Lesen-Pad. Android und iOS sind nachgestellt (Chromium mit deren Kennung).
// node lesepositiontest.mjs <base>
import { chromium, devices } from 'playwright'
import { readFileSync } from 'node:fs'
const base = process.argv[2] || 'http://127.0.0.1:5093'
const key = readFileSync(process.env.NEXTPAD_KEY_FILE || process.env.HOME + '/.cache/nextpad-data/api-keys.txt', 'utf8').trim()
const b = await chromium.launch(); let ok = 0, fail = 0
const check = (n, c, x = '') => { c ? ok++ : fail++; console.log((c ? 'ok   ' : 'FAIL ') + n + (c ? '' : ' ' + x)) }
const btn = l => `button[aria-label="${l}"]`
const FARBEN = btn('Autorenfarben ein/aus'), INHALT = btn('Inhaltsverzeichnis ein/aus'), STAENDE = btn('Frühere Stände ansehen')
const SCHRITTE = [['Autorenfarben aus', FARBEN], ['Autorenfarben ein', FARBEN], ['Inhalt', INHALT],
  ['Inhalt schließen', btn('Inhaltsverzeichnis schließen')], ['Dunkel', btn('Dunkler Modus ein/aus')],
  ['Export', btn('Teilen und exportieren')], ['Export zu', btn('Teilen und exportieren')],
  ['Zeitleiste', STAENDE], ['Zeitleiste zu', STAENDE]]

for (const [geraet, opts] of [['Desktop', { viewport: { width: 1280, height: 700 } }], ['Android', devices['Pixel 7']], ['iOS', devices['iPhone 13']]]) {
  const p = await (await b.newContext(opts)).newPage(); const fehler = []; p.on('pageerror', e => fehler.push(e.message))
  await p.goto(base + '/open?padname=leseposition-' + Date.now().toString().slice(-6)); await p.waitForSelector('.ProseMirror')
  // Hinweis „Pad ist offen“ wegschließen: Solange er oben klebt, ist die Seite höher als der Bildschirm (eigener Fehler)
  if (await p.isVisible('#schutz-tipp')) await p.click('#schutz-tipp button:has-text("Schließen")')
  await p.click('.ProseMirror')
  await p.keyboard.type('# Anfang\n'); for (let i = 1; i <= 80; i++) await p.keyboard.type(`Zeile ${i}\n`)
  // Cursor steht am Ende; zum Lesen nach oben scrollen. Leseposition = Lage einer Textzeile im Editorbereich
  // (nicht scrollTop: auf schmalen Bildschirmen steht das Inhaltsverzeichnis über dem Text, der Browser hält
  // die Zeile beim Öffnen und Schließen per Scroll-Anchoring an ihrem Platz). Gemessen ab Oberkante des
  // Editorbereichs: Die Seite ist etwas höher als das Fenster, Playwright scrollt sie, um Knöpfe zu erreichen.
  const top = () => p.evaluate(() => document.getElementById('editorcontainerbox').scrollTop)
  const zeile = () => p.evaluate(() => Math.round([...document.querySelectorAll('.ProseMirror p')].find(e => e.textContent === 'Zeile 12').getBoundingClientRect().top - document.getElementById('editorcontainerbox').getBoundingClientRect().top))
  const setTop = y => p.evaluate(y => { document.getElementById('editorcontainerbox').scrollTop = y }, y)
  const gedrueckt = async s => await p.getAttribute(s, 'aria-pressed') === 'true' && await p.$eval(s, e => e.classList.contains('selected'))
  const settle = () => p.evaluate(() => new Promise(r => requestAnimationFrame(() => requestAnimationFrame(() => setTimeout(r, 50)))))
  check(`${geraet}: Dokument länger als Fenster`, await p.evaluate(() => { const c = document.getElementById('editorcontainerbox'); return c.scrollHeight > c.clientHeight + 500 }))
  for (const [name, sel] of SCHRITTE) {
    await setTop(400); await settle(); const vorher = await zeile()
    await p.click(sel); await settle()
    if (name === 'Zeitleiste') await p.waitForSelector('#timeline:not([aria-busy])')
    if (name === 'Inhalt schließen') check(`${geraet}: Fokus zurück am Inhalt-Knopf, nicht mehr gedrückt`, await p.$eval(INHALT, e => document.activeElement === e) && !await gedrueckt(INHALT))
    // Auf schmalen Bildschirmen steht das Verzeichnis oben im Text: zum Schließen scrollt man hinauf und bleibt dort
    if (name === 'Inhalt schließen' && geraet !== 'Desktop') { const t = await top(); check(`${geraet}, ${name}: bleibt oben statt zum Cursor`, t === 0, `scrollTop ${t}`); continue }
    const y = await zeile(); check(`${geraet}, ${name}: Leseposition bleibt`, Math.abs(y - vorher) <= 2, `Zeile 12 von ${vorher} nach ${y} px`)
    if (name === 'Autorenfarben aus') {
      // hervorgehoben bei ausgeblendeten Farben, aria-pressed nennt den Zustand der Farben selbst
      check(`${geraet}: Autorenfarben-Knopf hervorgehoben, Farben aus`, await p.getAttribute(FARBEN, 'aria-pressed') === 'false' && await p.$eval(FARBEN, e => e.classList.contains('selected')))
      check(`${geraet}: Fokus bleibt auf dem Knopf`, await p.$eval(FARBEN, e => document.activeElement === e))
    }
    if (name === 'Inhalt') check(`${geraet}: Inhalt-Knopf gedrückt`, await gedrueckt(INHALT))
    if (name === 'Dunkel') check(`${geraet}: dunkler Modus an`, await p.evaluate(() => document.documentElement.dataset.theme) === 'dark')
    if (name.startsWith('Export')) check(`${geraet}, ${name}: Fenster ${name === 'Export' ? 'offen' : 'geschlossen'}`, await p.isVisible('#statusbar .popup:has(a[href$="/export/pdf"])') === (name === 'Export'))
    if (name.startsWith('Zeitleiste')) check(`${geraet}, ${name}: Knopf nennt den Zustand`, await gedrueckt(STAENDE) === (name === 'Zeitleiste') && await p.isVisible('#timeline') === (name === 'Zeitleiste'))
  }
  check(`${geraet}: Autorenfarben wieder sichtbar`, !(await p.evaluate(() => document.getElementById('editor').classList.contains('no-colors'))))
  await setTop(0); await settle()
  await p.click(btn('Fett (Strg+B)')); await settle()
  check(`${geraet}, Fett: springt zur Änderung am Cursor`, await top() > 500, `scrollTop ${await top()}`)
  // Nur-Lesen-Pad: kein Cursor, der Editor meldet keine Änderungen; der Knopf zeigt seinen Zustand trotzdem
  const ro = (await (await fetch(`${base}/api/1.2/getReadOnlyID`, { method: 'POST', body: new URLSearchParams({ apikey: key, padID: decodeURIComponent(new URL(p.url()).pathname.split('/').pop()) }) })).json()).data.readOnlyID
  await p.goto(`${base}/p/${ro}`); await p.waitForFunction(() => document.querySelector('.ProseMirror')?.textContent.includes('Zeile 80'))
  await setTop(400); await settle(); const vorher = await zeile()
  await p.click(FARBEN); await settle()
  check(`${geraet}, nur lesen: Leseposition bleibt`, Math.abs(await zeile() - vorher) <= 2, `Zeile 12 von ${vorher} nach ${await zeile()} px`)
  check(`${geraet}, nur lesen: Farben aus, Knopf zeigt es`, await p.getAttribute(FARBEN, 'aria-pressed') === 'false' && await p.$eval(FARBEN, e => e.classList.contains('selected')))
  check(`${geraet}: keine Skriptfehler`, fehler.length === 0, fehler.join(' | '))
  await p.context().close()
}
await b.close(); console.log(`${ok} ok, ${fail} fehlgeschlagen`); process.exit(fail ? 1 : 0)
