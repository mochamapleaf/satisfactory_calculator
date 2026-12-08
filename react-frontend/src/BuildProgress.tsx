// Build progress against a save (memo step 24): which planned machines are still to place, which stand at another
// clock, and which miss a belt, pipe or power line. The save is read by geo/saveWorker.ts (the parser is downloaded
// only when a file is chosen); the comparison is saveProgress.ts. Generators are left out: the save stores them
// without a recipe.
import { useEffect, useMemo, useRef, useState } from 'react'
import { Icon } from './Icon'
import { t } from './i18n'
import { dn, fmt, isLiquid, type GameData, type Plan } from './solver'
import { clusters, matchScore, progress, type Missing } from './saveProgress'
import { SAVE_MAX_MB, SAVE_TIMEOUT_S, type SaveMachine, type SaveSummary } from './geo/saveImport'

const MISSING: Record<Missing, [string, string]> = {
  belt_in: ['no input belt', '没接输入传送带'], belt_out: ['no output belt', '没接输出传送带'],
  pipe_in: ['no input pipe', '没接输入管道'], pipe_out: ['no output pipe', '没接输出管道'], power: ['no power', '没通电'],
}

export default function BuildProgress({ data, plan }: { data: GameData; plan: Plan }) {
  const [machines, setMachines] = useState<SaveMachine[] | null>(null)
  const [file, setFile] = useState('')
  const [busy, setBusy] = useState<number | null>(null)
  const [error, setError] = useState<string | null>(null)
  const [pick, setPick] = useState<number | 'all' | null>(null)
  const worker = useRef<Worker | null>(null)
  const timer = useRef<number | null>(null)
  const end = () => {
    worker.current?.terminate(); worker.current = null
    if (timer.current !== null) { clearTimeout(timer.current); timer.current = null }
    setBusy(null)
  }
  useEffect(() => () => { worker.current?.terminate(); if (timer.current !== null) clearTimeout(timer.current) }, [])

  const load = (f: File) => {
    setError(null)
    const mb = f.size / 1e6
    if (mb > SAVE_MAX_MB) { setError(t(`The file is ${fmt(mb, 0)} MB; the limit is ${SAVE_MAX_MB} MB.`, `文件 ${fmt(mb, 0)} MB，上限是 ${SAVE_MAX_MB} MB。`)); return }
    setBusy(0)
    f.arrayBuffer().then(buf => {
      const w = new Worker(new URL('./geo/saveWorker.ts', import.meta.url), { type: 'module' })
      worker.current = w
      timer.current = window.setTimeout(() => { end(); setError(t(`No result after ${SAVE_TIMEOUT_S} s; stopped.`, `${SAVE_TIMEOUT_S} 秒还没读完，已停止。`)) }, SAVE_TIMEOUT_S * 1000)
      w.onmessage = (e: MessageEvent<{ progress?: number; summary?: SaveSummary; error?: string }>) => {
        if (e.data.progress !== undefined) { setBusy(e.data.progress); return }
        end()
        if (!e.data.summary) { setError(e.data.error ?? t('unknown error', '未知错误')); return }
        setMachines(e.data.summary.machineList ?? []); setFile(f.name); setPick(null)
      }
      w.onerror = ev => { end(); setError(ev.message || t('The save could not be read', '读不了这个存档')) }
      w.postMessage({ buf, name: f.name, recipes: data.recipes.map(r => r.id) }, [buf])
    }).catch(err => { end(); setError(String((err as Error)?.message ?? err)) })
  }

  const lite = useMemo(() => plan.recipes.filter(r => !r.id.startsWith('Generator_')).map(r => ({
    id: r.id, machines: r.machines, groups: r.groups, inputs: r.inputs, outputs: r.outputs,
  })), [plan])
  const groups = useMemo(() => (machines ? clusters(machines) : []), [machines])
  const best = useMemo(() => {
    if (!groups.length) return null
    let b = groups[0], s = -Infinity
    for (const g of groups) { const x = matchScore(lite, g.machines); if (x > s) { s = x; b = g } }
    return b.id
  }, [groups, lite])
  const chosen = pick ?? best
  const ms = machines ? (chosen === 'all' || chosen === null ? machines : groups.find(g => g.id === chosen)?.machines ?? []) : []
  const res = machines ? progress(lite, ms, id => isLiquid(data, id)) : null
  const rname = (id: string) => { const r = data.recipes.find(x => x.id === id); return r ? dn(r, data.game, r.name) : id.replace(/^Recipe_(Alternate_)?|_C$/g, '') }
  const icon = (id: string) => data.recipes.find(x => x.id === id)?.out[0]?.[0]
  const km = (v: number) => fmt(v / 1000, 2)

  return (
    <details className="buildprog">
      <summary><h3>{t('Build progress (from a save)', '施工进度（对照存档）')}{file ? ` · ${file}` : ''}</h3></summary>
      <p className="hint">{t('Reads a .sav in this browser (nothing is uploaded) and compares this plan with the machines already built: what is still to place, machines at another clock, and machines missing a belt, pipe or power line.', '在浏览器里读取 .sav（不上传），把本方案和已建的机器对比：还要摆哪些、哪些时钟不对、哪些没接传送带、管道或电。')}</p>
      {busy === null
        ? <label className="filebtn">{t('Choose a .sav file', '选择 .sav 文件')}
          <input type="file" accept=".sav" aria-label={t('Save file for build progress', '对照用的存档文件')} onChange={e => { const f = e.target.files?.[0]; if (f) load(f); e.target.value = '' }} /></label>
        : <p className="solving small" role="status">{t(`Reading the save… ${fmt(busy * 100, 0)}%`, `正在读取存档… ${fmt(busy * 100, 0)}%`)} <button className="linkbtn" onClick={end}>{t('Cancel', '取消')}</button></p>}
      {error && <p className="warn small">{t('Could not read the save: ', '读取存档失败：')}{error}</p>}
      {machines && res && <>
        <div className="row small">
          <span className="grow">{t('Compare with', '对照')}</span>
          <select value={String(chosen)} onChange={e => setPick(e.target.value === 'all' ? 'all' : +e.target.value)} aria-label={t('Factory in the save', '存档里的工厂')}>
            {groups.slice(0, 40).map(g => <option key={g.id} value={g.id}>
              {t(`Factory at ${km(g.x)}, ${km(g.y)} km · ${g.machines.length} machines`, `位于 ${km(g.x)}, ${km(g.y)} km 的工厂 · ${g.machines.length} 台机器`)}{g.id === best ? t(' (closest to this plan)', '（最接近本方案）') : ''}
            </option>)}
            <option value="all">{t(`Whole save · ${machines.length} machines`, `整个存档 · ${machines.length} 台机器`)}</option>
          </select>
        </div>
        <p className="small"><b>{t(`${fmt(res.done * 100, 0)}% of the planned capacity built`, `已建成计划产能的 ${fmt(res.done * 100, 0)}%`)}</b>{t(` · ${res.built} of ${res.planned} machines`, ` · ${res.planned} 台中已有 ${res.built} 台`)}</p>
        <div className="tablewrap"><table>
          <thead><tr>
            <th>{t('Recipe', '配方')}</th><th className="num">{t('Planned', '计划')}</th><th className="num">{t('Built', '已建')}</th>
            <th className="num">{t('To place', '还要摆')}</th><th>{t('Check', '要检查')}</th>
          </tr></thead>
          <tbody>
            {res.rows.map(r => {
              const issues = (Object.keys(MISSING) as Missing[]).filter(k => r.missing[k] > 0).map(k => `${r.missing[k]} ${t(...MISSING[k])}`)
              if (r.wrongClock) issues.unshift(t(`${r.wrongClock} at another clock`, `${r.wrongClock} 台时钟和方案不同`))
              return <tr key={r.id}>
                <td>{icon(r.id) && <Icon id={icon(r.id)!} size={16} />}{rname(r.id)}</td>
                <td className="num">{r.planned}</td>
                <td className="num">{r.built}{r.builtCapacity !== r.built ? <span className="muted"> ({t('capacity', '产能')} {fmt(r.builtCapacity, 2)}/{fmt(r.plannedCapacity, 2)})</span> : null}</td>
                <td className="num">{r.toPlace || (r.built > r.planned ? <span className="muted">+{r.built - r.planned}</span> : '✓')}</td>
                <td className="small">{issues.join(t(', ', '，')) || '—'}</td>
              </tr>
            })}
          </tbody>
        </table></div>
        {res.other.length > 0 && <p className="hint">{t('Also built here, not in this plan: ', '这里还有方案外的配方：')}{res.other.slice(0, 8).map(o => `${rname(o.recipe)} ×${o.count}`).join(t(', ', '，'))}{res.other.length > 8 ? t(` and ${res.other.length - 8} more`, ` 等 ${res.other.length} 种`) : ''}</p>}
        <p className="hint">{t('Machines within 60 m of each other count as one factory. Clocks compare with the plan within 0.5 %. A machine whose inputs come by one belt through a merger counts as connected.', '相距 60 m 以内的机器算同一座工厂。时钟与方案相差 0.5% 以内算一致。多种原料经合流器走一条带也算已接。')}</p>
      </>}
    </details>
  )
}
