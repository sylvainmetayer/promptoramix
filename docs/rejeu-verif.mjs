// Compare les règles de rejeu.html à celles du moteur Rust (`linkx-cli --legal`), position par position.
//   cargo build --release --bin linkx-cli
//   node docs/rejeu-verif.mjs [export-parties.json | notations.txt …]   (sans argument : parties aléatoires)
import { spawnSync } from 'node:child_process'
import { readFileSync } from 'node:fs'
import { fileURLToPath } from 'node:url'
import vm from 'node:vm'

const html = readFileSync(new URL('./rejeu.html', import.meta.url), 'utf8')
const ctx = vm.createContext({})
vm.runInContext(html.match(/<script id="moteur">([\s\S]*?)<\/script>/)[1], ctx)

// Même sortie que `--legal` : « finished Some(0) », ou « blue 11 12 … » (coups triés).
const ligne = (notation) => {
  const r = ctx.rejouer(notation)
  if (r.erreur) return `error ${r.erreur.rang} ${r.erreur.motif}`
  const pos = r.etapes.length ? r.etapes.at(-1).pos : r.depart
  if (pos.issue) return `finished ${pos.issue.gagnant === null ? 'None' : `Some(${pos.issue.gagnant})`}`
  return `${pos.trait ? 'white' : 'blue'} ${ctx.coupsLegaux(pos, pos.trait).join(' ')}`
}

const games = []
for (const f of process.argv.slice(2)) {
  const t = readFileSync(f, 'utf8')
  const j = t.trimStart().startsWith('{') ? JSON.parse(t) : null
  games.push(...(j ? (j.parties ? j.parties.map((p) => p.notation) : [j.record]) : t.split('\n')))
}
if (!process.argv[2]) {
  let seed = 7
  const rand = () => ((seed = (Math.imul(seed, 1664525) + 1013904223) >>> 0) / 2 ** 32)
  for (let g = 0; g < 200; g++) {
    let rec = g % 2 ? 'w' : ''
    for (;;) {
      const r = ctx.rejouer(rec), pos = r.etapes.length ? r.etapes.at(-1).pos : r.depart
      if (pos.issue) break
      const legal = ctx.coupsLegaux(pos, pos.trait)
      rec = `${rec} ${legal[Math.floor(rand() * legal.length)]}`.trim()
    }
    games.push(rec)
  }
}

// Chaque préfixe de chaque partie (une passe écrite suit le coup qui la cause).
const prefixes = ['']
for (const g of games) {
  const tokens = g.split(/\s+/).filter(Boolean)
  for (let n = 1; n <= tokens.length; n++) if (tokens[n - 1] !== '--') prefixes.push(tokens.slice(0, n).join(' '))
}
const bin = fileURLToPath(new URL('../target/release/linkx-cli', import.meta.url))
const out = spawnSync(bin, ['--legal'], { input: prefixes.join('\n') + '\n', encoding: 'utf8', maxBuffer: 1 << 29 })
if (out.error || out.status !== 0) {
  console.error(`linkx-cli --legal a échoué (${out.error?.message ?? out.stderr}) : cargo build --release --bin linkx-cli`)
  process.exit(2)
}
const got = out.stdout.trimEnd().split('\n')
let bad = 0
prefixes.forEach((p, i) => {
  const mine = ligne(p)
  if (mine !== got[i] && bad++ < 5) console.log(`ÉCART sur « ${p} »\n  Rust : ${got[i]}\n  page : ${mine}`)
})
console.log(`${prefixes.length} positions de ${games.length} parties : ${bad} écart(s)`)
process.exit(bad ? 1 : 0)
