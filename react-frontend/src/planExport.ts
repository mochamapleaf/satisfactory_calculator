// Plan as a table for spreadsheets (memo step 28): CSV download and tab-separated copy.
export type Cell = string | number
/** Rows joined with `sep`; cells with the separator, quotes or line breaks are quoted (RFC 4180). */
export function delimited(rows: Cell[][], sep: ',' | '\t'): string {
  const cell = (c: Cell) => {
    const s = typeof c === 'number' ? String(Math.round(c * 1e4) / 1e4) : c
    return s.includes(sep) || /["\r\n]/.test(s) ? `"${s.replace(/"/g, '""')}"` : s
  }
  return rows.map(r => r.map(cell).join(sep)).join('\r\n') + '\r\n'
}
/** Save `text` as a file; a BOM so Excel reads UTF-8 (Chinese names). */
export function download(name: string, text: string) {
  const url = URL.createObjectURL(new Blob(['﻿' + text], { type: 'text/csv;charset=utf-8' }))
  const a = document.createElement('a')
  a.href = url; a.download = name
  document.body.appendChild(a); a.click(); a.remove()
  setTimeout(() => URL.revokeObjectURL(url), 1000)
}
