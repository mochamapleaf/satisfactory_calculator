// Sub-factories (memo step 27): give each recipe of the plan a factory; each factory lists its
// buildings and what it ships to and from the others. The split is of the one plan the solver chose.
import { useState } from 'react'
import { Icon } from './Icon'
import { t } from './i18n'
import { fmt, itemName, type GameData, type Plan, type Settings } from './solver'
import { split, RAW, SUPPLY, TARGET, SURPLUS } from './factorySplit'

interface Props {
  data: GameData; plan: Plan; settings: Settings; setSettings: (f: (s: Settings) => Settings) => void
  recipeName: (id: string) => string; buildingName: (b: string) => string; buildingIcon: (b: string) => string | undefined
}

export default function SubFactories({ data, plan, settings: s, setSettings, recipeName, buildingName, buildingIcon }: Props) {
  const of = s.sub_factories ?? {}
  const [added, setAdded] = useState<string[]>([])
  const [draft, setDraft] = useState('')
  const main = t('Main factory', '主工厂')
  const names = [...new Set([...Object.values(of), ...added])].filter(Boolean)
  const recipes = plan.recipes.filter(r => r.machines > 1e-9)
  const facs = split(recipes, plan.flows, of, '')
  const label = (n: string) => (n === '' ? main : n === RAW ? t('mines', '矿点') : n === SUPPLY ? t('available inputs', '可用输入') : n === TARGET ? t('targets', '目标产出') : n === SURPLUS ? t('surplus', '多余') : n)
  const assign = (rid: string, name: string) => setSettings(x => {
    const m = { ...(x.sub_factories ?? {}) }
    if (name) m[rid] = name
    else delete m[rid]
    return { ...x, sub_factories: m }
  })
  const add = () => {
    const n = draft.trim()
    if (n && n !== main && !names.includes(n)) setAdded([...added, n])
    setDraft('')
  }
  return (
    <details className="buildprog" open={names.length > 0}>
      <summary><h3>{t('Sub-factories', '子工厂')}{facs.length > 1 ? t(` · ${facs.length} factories`, ` · ${facs.length} 座`) : ''}</h3></summary>
      <p className="hint">{t('Split this plan into several factories, for example an outpost next to a resource node: pick a factory for each recipe. Each factory lists its buildings and what it ships; together they are this plan.', '把方案拆成几座工厂，例如矿点旁的前哨：给每个配方选一座工厂。下面列出每座工厂的建筑和进出货，加起来就是本方案。')}</p>
      <div className="row small">
        <input value={draft} onChange={e => setDraft(e.target.value)} onKeyDown={e => { if (e.key === 'Enter') add() }}
          placeholder={t('New factory name', '新工厂名称')} aria-label={t('New factory name', '新工厂名称')} />
        <button type="button" className="tabbtn" onClick={add} disabled={!draft.trim() || draft.trim() === main || names.includes(draft.trim())}>{t('Add', '添加')}</button>
      </div>
      {names.length > 0 && <div className="tablewrap"><table>
        <thead><tr><th>{t('Recipe', '配方')}</th><th>{t('Factory', '工厂')}</th></tr></thead>
        <tbody>{recipes.map(r => <tr key={r.id + '#' + r.mode}>
          <td><Icon id={r.outputs[0]?.item} />{recipeName(r.id)}</td>
          <td><select value={of[r.id] ?? ''} onChange={e => assign(r.id, e.target.value)} aria-label={t(`Factory for ${recipeName(r.id)}`, `${recipeName(r.id)}所在工厂`)}>
            <option value="">{main}</option>
            {names.map(n => <option key={n} value={n}>{n}</option>)}
          </select></td>
        </tr>)}</tbody>
      </table></div>}
      {names.length > 0 && <div className="subfacs">{facs.map(f => <div key={f.name} className="subfac">
        <b>{label(f.name)}</b> <span className="muted">· {fmt(f.power, 1)} MW</span>
        <ul className="chips">{[...f.machines].map(([b, n]) => <li key={b}><Icon id={buildingIcon(b)} size={16} /><b>{fmt(n)}×</b> {buildingName(b)}</li>)}</ul>
        <div className="small"><b>{t('In', '进货')}</b>{f.imports.length ? f.imports.map(x => <div key={x.item + x.peer}><Icon id={x.item} size={16} />{fmt(x.rate)}{t('/min', '/分钟')} {itemName(data, x.item)} ← {label(x.peer)}</div>) : <span className="muted"> —</span>}</div>
        <div className="small"><b>{t('Out', '出货')}</b>{f.exports.length ? f.exports.map(x => <div key={x.item + x.peer}><Icon id={x.item} size={16} />{fmt(x.rate)}{t('/min', '/分钟')} {itemName(data, x.item)} → {label(x.peer)}</div>) : <span className="muted"> —</span>}</div>
      </div>)}</div>}
    </details>
  )
}
