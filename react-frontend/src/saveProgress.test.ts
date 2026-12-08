// node --test src/saveProgress.test.ts (memo step 24)
import { test } from 'node:test'
import assert from 'node:assert/strict'
import { clusters, matchScore, progress, type PlanRecipeLite } from './saveProgress.ts'
import type { SaveMachine } from './geo/saveImport.ts'

const m = (recipe: string, x: number, y: number, o: Partial<SaveMachine> = {}): SaveMachine => ({
  recipe, building: 'Build_ConstructorMk1_C', clock: 1, x, y,
  beltIn: [1, 1], beltOut: [1, 1], pipeIn: [0, 0], pipeOut: [0, 0], power: true, ...o,
})
const plate: PlanRecipeLite = { id: 'Recipe_IronPlate_C', machines: 3, groups: [{ count: 2, clock_percent: 100 }, { count: 1, clock_percent: 50 }], inputs: [{ item: 'ingot' }], outputs: [{ item: 'plate' }] }
const oil: PlanRecipeLite = { id: 'Recipe_Plastic_C', machines: 1, groups: [{ count: 1, clock_percent: 100 }], inputs: [{ item: 'oil' }], outputs: [{ item: 'plastic' }, { item: 'residue' }] }
const liquid = (i: string) => i === 'oil' || i === 'residue'

test('clusters: machines within the link distance form one factory', () => {
  const ms = [m('a', 0, 0), m('a', 30, 0), m('a', 80, 0), m('a', 1000, 0)]
  const c = clusters(ms)
  assert.equal(c.length, 2)
  assert.equal(c[0].machines.length, 3) // 0–30–80 chained, 1000 apart
})

test('progress: to place, capacity, wrong clocks and missing connections', () => {
  const ms = [
    m('Recipe_IronPlate_C', 0, 0),
    m('Recipe_IronPlate_C', 10, 0, { clock: 0.75, beltIn: [0, 1] }),
    m('Recipe_Plastic_C', 20, 0, { pipeIn: [0, 1], beltIn: [0, 1], beltOut: [1, 1], pipeOut: [0, 1], power: false }),
    m('Recipe_Screw_C', 30, 0),
  ]
  const p = progress([plate, oil], ms, liquid)
  const r = p.rows[0]
  assert.equal(r.planned, 3); assert.equal(r.built, 2); assert.equal(r.toPlace, 1)
  assert.equal(r.plannedCapacity, 2.5); assert.equal(r.builtCapacity, 1.75)
  assert.equal(r.wrongClock, 1) // 75 % is neither 100 % nor 50 %
  assert.equal(r.missing.belt_in, 1)
  const o = p.rows[1]
  // plastic: oil (fluid) in, solid plastic out, fluid residue out; its empty belt input is not needed
  assert.deepEqual(o.missing, { belt_in: 0, belt_out: 0, pipe_in: 1, pipe_out: 1, power: 1 })
  assert.deepEqual(p.other, [{ recipe: 'Recipe_Screw_C', count: 1 }])
  assert.equal(p.planned, 4); assert.equal(p.built, 3)
  assert.ok(Math.abs(p.done - (1.75 + 1) / 3.5) < 1e-9)
})

test('matchScore prefers the factory that builds the plan', () => {
  const a = [m('Recipe_IronPlate_C', 0, 0), m('Recipe_IronPlate_C', 0, 0), m('Recipe_IronPlate_C', 0, 0)]
  const b = [m('Recipe_Screw_C', 0, 0), m('Recipe_IronPlate_C', 0, 0)]
  assert.ok(matchScore([plate], a) > matchScore([plate], b))
  assert.equal(matchScore([plate], a), 1)
  // a big factory that builds the plan beats a lone machine of another recipe
  const big = [m('Recipe_IronPlate_C', 0, 0), ...Array.from({ length: 30 }, () => m('Recipe_Screw_C', 0, 0))]
  assert.ok(matchScore([plate], big) > matchScore([plate], [m('Recipe_Wire_C', 0, 0)]))
})
