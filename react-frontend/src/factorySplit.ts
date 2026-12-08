// Sub-factories (memo step 27): split one solved plan into factories by recipe, and list what each
// one builds and what moves between them. The flows are the plan's own (flows.rs splits each
// producer's output over its consumers), so the shipments add up to the one plan the solver chose.
export interface FlowLite { from: string; to: string; item: string; rate: number }
export interface RecipeLite { id: string; building: string; machines: number; power: number }
export interface Ship { item: string; rate: number; peer: string }
export interface SubFactory { name: string; recipes: RecipeLite[]; machines: Map<string, number>; power: number; imports: Ship[]; exports: Ship[] }

/** Peer names for nodes that are not recipes. */
export const RAW = '#raw', SUPPLY = '#supply', TARGET = '#target', SURPLUS = '#surplus'

export function split(recipes: RecipeLite[], flows: FlowLite[], of: Record<string, string>, main: string): SubFactory[] {
  const home = (node: string): string => {
    if (node.startsWith('r:')) return of[node.slice(2)] || main
    if (node.startsWith('raw:')) return RAW
    if (node.startsWith('sup:')) return SUPPLY
    if (node.startsWith('out:')) return TARGET
    return SURPLUS
  }
  const fs = new Map<string, SubFactory>()
  const get = (name: string) => {
    let f = fs.get(name)
    if (!f) { f = { name, recipes: [], machines: new Map(), power: 0, imports: [], exports: [] }; fs.set(name, f) }
    return f
  }
  get(main)
  for (const r of recipes) {
    const f = get(of[r.id] || main)
    f.recipes.push(r)
    f.machines.set(r.building, (f.machines.get(r.building) ?? 0) + r.machines)
    f.power += r.power
  }
  const add = (list: Ship[], item: string, peer: string, rate: number) => {
    const s = list.find(x => x.item === item && x.peer === peer)
    if (s) s.rate += rate
    else list.push({ item, peer, rate })
  }
  for (const fl of flows) {
    const a = home(fl.from), b = home(fl.to)
    if (a === b) continue
    if (fs.has(a)) add(fs.get(a)!.exports, fl.item, b, fl.rate)
    if (fs.has(b)) add(fs.get(b)!.imports, fl.item, a, fl.rate)
  }
  const out = [...fs.values()].filter(f => f.name === main || f.recipes.length)
  for (const f of out) for (const l of [f.imports, f.exports]) l.sort((x, y) => x.peer.localeCompare(y.peer) || y.rate - x.rate)
  return out
}
