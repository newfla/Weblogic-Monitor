import { useState, useEffect } from 'react'
import { invoke } from '@tauri-apps/api/core'
import PieChart from './PieChart'

export default function ServerList({ host, user, password }) {
  const [servers, setServers] = useState([])
  const [loading, setLoading] = useState(false)
  const [error, setError] = useState('')
  const [sortField, setSortField] = useState('name')
  const [sortAsc, setSortAsc] = useState(true)

  useEffect(() => {
    loadServers()
  }, [host, user, password])

  const loadServers = async () => {
    setLoading(true)
    setError('')
    try {
      const result = await invoke('get_servers', { host, user, password })
      setServers(result)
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

  const sortedServers = [...servers].sort((a, b) => {
    const va = sortField === 'name' ? a.name : a.state
    const vb = sortField === 'name' ? b.name : b.state
    if (va < vb) return sortAsc ? -1 : 1
    if (va > vb) return sortAsc ? 1 : -1
    return 0
  })

  const now = new Date().toLocaleString('it-IT')

  return (
    <section className="servers-view">
      <header className="section-header">
        <h1>Stato Server</h1>
        <button className="refresh-btn" onClick={loadServers}>
          Aggiorna
        </button>
      </header>

      <PieChart servers={servers} />

      {error && <div className="error">{error}</div>}

      {loading && <div className="loading">Caricamento server...</div>}

      {!loading && !error && (
        <table className="servers-table">
          <thead>
            <tr>
              <th
                onClick={() => handleSort('name')}
                className={`sortable ${sortField === 'name' ? 'sorted' : ''}`}
              >
                Nome {sortField === 'name' ? (sortAsc ? '▲' : '▼') : '↕'}
              </th>
              <th
                onClick={() => handleSort('state')}
                className={`sortable ${sortField === 'state' ? 'sorted' : ''}`}
              >
                Stato {sortField === 'state' ? (sortAsc ? '▲' : '▼') : '↕'}
              </th>
              <th>Aggiornamento</th>
            </tr>
          </thead>
          <tbody>
            {sortedServers.map((s) => (
              <tr key={s.name}>
                <td>{s.name}</td>
                <td>
                  <span className={`badge badge-${s.state.toLowerCase()}`}>
                    {s.state}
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
