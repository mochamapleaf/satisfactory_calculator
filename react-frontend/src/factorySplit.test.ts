import { test } from 'node:test'
import assert from 'node:assert/strict'
import { split, RAW, TARGET } from './factorySplit.ts'

test('ships between sub-factories follow the plan flows', () => {
  const recipes = [
    { id: 'Ingot', building: 'Smelter', machines: 3, power: 12 },
    { id: 'Plate', building: 'Constructor', machines: 2, power: 8 },
  ]
  const flows = [
    { from: 'raw:Ore', to: 'r:Ingot', item: 'Ore', rate: 90 },
    { from: 'r:Ingot', to: 'r:Plate', item: 'Ingot', rate: 90 },
    { from: 'r:Plate', to: 'out:Plate', item: 'Plate', rate: 60 },
  ]
  const [main, out] = split(recipes, flows, { Ingot: 'Outpost' }, 'Main')
  assert.equal(main.name, 'Main')
  assert.deepEqual(main.imports, [{ item: 'Ingot', peer: 'Outpost', rate: 90 }])
  assert.deepEqual(main.exports, [{ item: 'Plate', peer: TARGET, rate: 60 }])
  assert.equal(out.name, 'Outpost')
  assert.equal(out.machines.get('Smelter'), 3)
  assert.equal(out.power, 12)
  assert.deepEqual(out.imports, [{ item: 'Ore', peer: RAW, rate: 90 }])
  assert.deepEqual(out.exports, [{ item: 'Ingot', peer: 'Main', rate: 90 }])
  // without an assignment everything is one factory, with no internal shipments
  const one = split(recipes, flows, {}, 'Main')
  assert.equal(one.length, 1)
  assert.equal(one[0].imports.length, 1)
})
