import { useState, useEffect } from 'react'
import { invoke } from '@tauri-apps/api/core'
import PieChart from './PieChart'
import { useTranslation } from '@/i18n/useTranslation'

export default function BridgeList({ host, user, password }) {
  const { t } = useTranslation()
  const [bridges, setBridges] = useState([])
  const [loading, setLoading] = useState(false)
  const [error, setError] = useState('')
  const [sortField, setSortField] = useState('name')
  const [sortAsc, setSortAsc] = useState(true)

  useEffect(() => {
    loadBridges()
  }, [host, user, password])

  const loadBridges = async () => {
    setLoading(true)
    setError('')
    try {
      const result = await invoke('get_bridges', { host, user, password })
      setBridges(result)
    } catch (err) {
      setError(String(err))
    } finally {
      setLoading(false)
    }
  }

  const handleSort = (field) => {
    if (sortField === field) {
      setSortAsc(!sortAsc)
    } else {
      setSortField(field)
      setSortAsc(true)
    }
  }

  const sortedBridges = [...bridges].sort((a, b) => {
    const va = sortField === 'name' ? a.name : sortField === 'server' ? a.server : a.state
    const vb = sortField === 'name' ? b.name : sortField === 'server' ? b.server : b.state
    if (va < vb) return sortAsc ? -1 : 1
    if (va > vb) return sortAsc ? 1 : -1
    return 0
  })

  const now = new Date().toLocaleString()

  return (
    <section className="servers-view">
      <header className="section-header">
        <h1>{t('bridges.title')}</h1>
        <button className="refresh-btn" onClick={loadBridges}>
          {t('bridges.refresh')}
        </button>
      </header>

      <PieChart servers={bridges} label="bridge" title={t('bridges.title')} loading={loading} />

      {error && <div className="error">{error}</div>}

      {loading && <div className="loading">{t('common.loading')}</div>}

      {!loading && !error && (
        <table className="servers-table">
          <thead>
            <tr>
              <th
                onClick={() => handleSort('name')}
                className={`sortable ${sortField === 'name' ? 'sorted' : ''}`}
              >
                {t('bridges.name')} {sortField === 'name' ? (sortAsc ? '▲' : '▼') : '↕'}
              </th>
              <th
                onClick={() => handleSort('server')}
                className={`sortable ${sortField === 'server' ? 'sorted' : ''}`}
              >
                {t('bridges.server')} {sortField === 'server' ? (sortAsc ? '▲' : '▼') : '↕'}
              </th>
              <th
                onClick={() => handleSort('state')}
                className={`sortable ${sortField === 'state' ? 'sorted' : ''}`}
              >
                {t('bridges.state')} {sortField === 'state' ? (sortAsc ? '▲' : '▼') : '↕'}
              </th>
              <th>{t('bridges.updated')}</th>
            </tr>
          </thead>
          <tbody>
            {sortedBridges.map((b) => (
              <tr key={b.name}>
                <td>{b.name.replace(/@.*$/, '')}</td>
                <td>{b.server.replace(/^@/, '')}</td>
                <td>
                  <span className={`badge badge-${b.state.toLowerCase()}`}>
                    {t(`states.${b.state.toUpperCase()}`)}
                  </span>
                </td>
                <td>{now}</td>
              </tr>
            ))}
          </tbody>
        </table>
      )}
    </section>
  )
}