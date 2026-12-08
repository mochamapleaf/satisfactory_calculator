// Build progress (memo step 24, survey §4.1): the plan against the machines a Satisfactory save already has.
// A save holds the whole world and a plan is one factory, so the machines are first grouped into factories
// (machines within LINK_M of each other, single linkage; MINE) and the factory closest to the plan is preselected.
// Per plan recipe: machines planned vs built, the capacity built (sum of clocks), machines whose clock differs from
// every clock the plan gives that recipe, and machines missing a connection the recipe needs (belt in / out,
// pipe in / out, power). Pure: tested in saveProgress.test.ts.
import type { SaveMachine } from './geo/saveImport.ts'

/** Machines closer than this (m) belong to one factory (MINE: a factory floor is ~8–20 m between machines). */
export const LINK_M = 60

export interface PlanRecipeLite {
  id: string; machines: number
  groups: { count: number; clock_percent: number }[]
  inputs: { item: string }[]; outputs: { item: string }[]
}

export interface Cluster { id: number; machines: SaveMachine[]; x: number; y: number }

/** Group machines into factories: connected components of "within LINK_M" (grid-hashed). */
export function clusters(ms: SaveMachine[], link = LINK_M): Cluster[] {
  const parent = ms.map((_, i) => i)
  const find = (i: number): number => { while (parent[i] !== i) { parent[i] = parent[parent[i]]; i = parent[i] } return i }
  const grid = new Map<string, number[]>()
  const key = (x: number, y: number) => `${Math.floor(x / link)},${Math.floor(y / link)}`
  ms.forEach((m, i) => { const k = key(m.x, m.y); grid.set(k, [...(grid.get(k) ?? []), i]) })
  ms.forEach((m, i) => {
    const gx = Math.floor(m.x / link), gy = Math.floor(m.y / link)
    for (let dx = -1; dx <= 1; dx++) for (let dy = -1; dy <= 1; dy++) {
      for (const j of grid.get(`${gx + dx},${gy + dy}`) ?? []) {
        if (j <= i) continue
        const o = ms[j]
        if (Math.hypot(o.x - m.x, o.y - m.y) <= link) parent[find(j)] = find(i)
      }
    }
  })
  const by = new Map<number, SaveMachine[]>()
  ms.forEach((m, i) => { const r = find(i); by.set(r, [...(by.get(r) ?? []), m]) })
  return [...by.values()]
    .sort((a, b) => b.length - a.length)
    .map((g, id) => ({ id, machines: g, x: g.reduce((s, m) => s + m.x, 0) / g.length, y: g.reduce((s, m) => s + m.y, 0) / g.length }))
}

/** How well a group of machines covers the plan: the share of planned machines matched by recipe; among groups
 *  that match as well, the one with fewer machines of other recipes (MINE). */
export function matchScore(plan: PlanRecipeLite[], ms: SaveMachine[]): number {
  const want = new Map(plan.map(r => [r.id, Math.ceil(r.machines - 1e-9)]))
  const total = [...want.values()].reduce((a, b) => a + b, 0)
  if (total <= 0) return 0
  const have = new Map<string, number>()
  for (const m of ms) have.set(m.recipe, (have.get(m.recipe) ?? 0) + 1)
  let hit = 0, other = 0
  for (const [r, n] of have) { const w = want.get(r); if (w === undefined) other += n; else hit += Math.min(n, w) }
  return hit / total - 0.01 * other / (hit + other || 1)
}

export type Missing = 'belt_in' | 'belt_out' | 'pipe_in' | 'pipe_out' | 'power'
export interface RecipeProgress {
  id: string
  planned: number; plannedCapacity: number
  built: number; builtCapacity: number
  /** whole machines still to place (planned − built, at least 0) */
  toPlace: number
  /** built machines whose clock is none of the plan's clocks for this recipe (±0.5 %) */
  wrongClock: number
  /** built machines missing each kind of connection the recipe needs */
  missing: Record<Missing, number>
}
export interface Progress {
  rows: RecipeProgress[]
  /** machines in the group whose recipe is not in the plan */
  other: { recipe: string; count: number }[]
  planned: number; built: number
  /** built capacity over planned capacity, capped per recipe at 1 */
  done: number
}

export function progress(plan: PlanRecipeLite[], ms: SaveMachine[], liquid: (item: string) => boolean): Progress {
  const by = new Map<string, SaveMachine[]>()
  for (const m of ms) by.set(m.recipe, [...(by.get(m.recipe) ?? []), m])
  let planned = 0, built = 0, capPlan = 0, capDone = 0
  const rows = plan.map(r => {
    const got = by.get(r.id) ?? []
    const plannedN = Math.ceil(r.machines - 1e-9)
    const plannedCapacity = r.groups.length ? r.groups.reduce((s, g) => s + g.count * g.clock_percent / 100, 0) : r.machines
    const builtCapacity = got.reduce((s, m) => s + m.clock, 0)
    const clocks = r.groups.map(g => g.clock_percent / 100)
    const wrongClock = clocks.length ? got.filter(m => !clocks.some(c => Math.abs(c - m.clock) <= 0.005)).length : 0
    const solidIn = r.inputs.some(l => !liquid(l.item)), fluidIn = r.inputs.some(l => liquid(l.item))
    const solidOut = r.outputs.some(l => !liquid(l.item)), fluidOut = r.outputs.some(l => liquid(l.item))
    const missing: Record<Missing, number> = { belt_in: 0, belt_out: 0, pipe_in: 0, pipe_out: 0, power: 0 }
    for (const m of got) {
      if (solidIn && m.beltIn[1] > 0 && m.beltIn[0] === 0) missing.belt_in++
      if (solidOut && m.beltOut[1] > 0 && m.beltOut[0] === 0) missing.belt_out++
      if (fluidIn && m.pipeIn[1] > 0 && m.pipeIn[0] === 0) missing.pipe_in++
      if (fluidOut && m.pipeOut[1] > 0 && m.pipeOut[0] === 0) missing.pipe_out++
      if (!m.power) missing.power++
    }
    planned += plannedN; built += Math.min(got.length, plannedN)
    capPlan += plannedCapacity; capDone += Math.min(builtCapacity, plannedCapacity)
    return { id: r.id, planned: plannedN, plannedCapacity, built: got.length, builtCapacity, toPlace: Math.max(0, plannedN - got.length), wrongClock, missing }
  })
  const inPlan = new Set(plan.map(r => r.id))
  const other = [...by].filter(([r]) => !inPlan.has(r)).map(([recipe, g]) => ({ recipe, count: g.length })).sort((a, b) => b.count - a.count)
  return { rows, other, planned, built, done: capPlan > 0 ? capDone / capPlan : 0 }
}
