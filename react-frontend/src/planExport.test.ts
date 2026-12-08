import { test } from 'node:test'
import assert from 'node:assert/strict'
import { delimited } from './planExport.ts'

test('quotes cells holding the separator, quotes or line breaks', () => {
  assert.equal(delimited([['a,b', 'say "hi"', 1.23456789], ['x', 'y\nz', 2]], ','), '"a,b","say ""hi""",1.2346\r\nx,"y\nz",2\r\n')
  assert.equal(delimited([['a,b', 'c']], '\t'), 'a,b\tc\r\n')
})
