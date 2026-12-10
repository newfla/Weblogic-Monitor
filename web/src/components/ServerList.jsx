import { useState, useEffect } from 'react'
import { invoke } from '@tauri-apps/api/core'
import PieChart from './PieChart'
import { useTranslation } from '@/i18n/useTranslation'

export default function ServerList({ host, user, password }) {
  const { t } = useTranslation()
  const [servers, setServers] = useState([])
  const [loading, setLoading] = useState(false)
  const [error, setError] = useState('')
  const [sortField, setSortField] = useState('name')
  const [sortAsc, setSortAsc] = useState(true)
  const [selectedServers, setSelectedServers] = useState(new Set())
  const [selectAll, setSelectAll] = useState(false)
  const [showConfirmModal, setShowConfirmModal] = useState(false)
  const [pendingAction, setPendingAction] = useState(null)
  const [toast, setToast] = useState(null)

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

  const sortedServers = [...servers].sort((a, b) => {
    const va = sortField === 'name' ? a.name : a.state
    const vb = sortField === 'name' ? b.name : b.state
    if (va < vb) return sortAsc ? -1 : 1
    if (va > vb) return sortAsc ? 1 : -1
    return 0
  })

  const handleSelectAll = (checked) => {
    setSelectAll(checked)
    if (checked) {
      setSelectedServers(new Set(sortedServers.map((s) => s.name)))
    } else {
      setSelectedServers(new Set())
    }
  }

  const handleSelectServer = (serverName, checked) => {
    setSelectedServers((prev) => {
      const next = new Set(prev)
      if (checked) next.add(serverName)
      else next.delete(serverName)
      return next
    })
  }

  useEffect(() => {
    setSelectAll(selectedServers.size === sortedServers.length && sortedServers.length > 0)
  }, [selectedServers, sortedServers.length])

  const handleSort = (field) => {
    if (sortField === field) {
      setSortAsc(!sortAsc)
    } else {
      setSortField(field)
      setSortAsc(true)
    }
  }

  const handleBulkAction = (action) => {
    setPendingAction(action)
    setShowConfirmModal(true)
  }

  const closeConfirmModal = () => {
    setShowConfirmModal(false)
    setPendingAction(null)
  }

  const executeBulkAction = async () => {
    const serverNames = Array.from(selectedServers)
    const commandMap = {
      start: 'start_server',
      shutdown: 'shutdown_server',
      forceShutdown: 'force_shutdown_server'
    }
    const command = commandMap[pendingAction]
    const toastKeyMap = {
      start: 'toastStartSuccess',
      shutdown: 'toastShutdownSuccess',
      forceShutdown: 'toastForceShutdownSuccess'
    }
    const toastKey = toastKeyMap[pendingAction]

    setShowConfirmModal(false)

    const results = await Promise.all(
      serverNames.map(async (name) => {
        try {
          await invoke(command, { host, user, password, serverName: name })
          return { name, success: true }
        } catch (err) {
          return { name, success: false, error: String(err) }
        }
      })
    )

    const successCount = results.filter((r) => r.success).length
    const totalCount = results.length
    const failed = results.filter((r) => !r.success)

    let toastMessage = t(`servers.${toastKey}`, { success: successCount, total: totalCount })
    if (failed.length > 0) {
      const errors = failed.map((f) => `${f.name}: ${f.error}`).join('; ')
      toastMessage += ` | ${t('servers.toastPartialFailure', { failed: failed.length, total: totalCount, errors })}`
    }

    setToast({ type: failed.length > 0 ? 'warning' : 'success', message: toastMessage })
    setTimeout(() => setToast(null), 5000)

    await loadServers()
    setSelectedServers(new Set())
    setPendingAction(null)
  }

  const now = new Date().toLocaleString()

  const allRunning = selectedServers.size > 0 &&
    Array.from(selectedServers).every((name) =>
      servers.find((s) => s.name === name)?.state === 'RUNNING'
    )
  const allShutdown = selectedServers.size > 0 &&
    Array.from(selectedServers).every((name) =>
      servers.find((s) => s.name === name)?.state === 'SHUTDOWN'
    )

  return (
    <section className="servers-view">
      <header className="section-header">
        <h1>{t('servers.title')}</h1>
        <button className="refresh-btn" onClick={loadServers}>
          {t('servers.refresh')}
        </button>
      </header>

      <PieChart servers={servers} label="server" title={t('servers.title')} loading={loading} />

      {error && <div className="error">{error}</div>}

      {loading && <div className="loading">{t('common.loading')}</div>}

      {!loading && !error && (
          <>
        <table className="servers-table">
          <thead>
            <tr>
              <th style={{ width: '40px' }}>
                <input
                  type="checkbox"
                  checked={selectAll}
                  onChange={(e) => handleSelectAll(e.target.checked)}
                />
              </th>
              <th
                onClick={() => handleSort('name')}
                className={`sortable ${sortField === 'name' ? 'sorted' : ''}`}
              >
                {t('servers.name')} {sortField === 'name' ? (sortAsc ? '▲' : '▼') : '↕'}
              </th>
              <th
                onClick={() => handleSort('state')}
                className={`sortable ${sortField === 'state' ? 'sorted' : ''}`}
              >
                {t('servers.state')} {sortField === 'state' ? (sortAsc ? '▲' : '▼') : '↕'}
              </th>
              <th>{t('servers.updated')}</th>
            </tr>
          </thead>
          <tbody>
            {sortedServers.map((s) => (
              <tr key={s.name}>
                <td>
                  <input
                    type="checkbox"
                    checked={selectedServers.has(s.name)}
                    onChange={(e) => handleSelectServer(s.name, e.target.checked)}
                  />
                </td>
                <td>{s.name}</td>
                <td>
                  <span className={`badge badge-${s.state.toLowerCase()}`}>
                    {t(`states.${s.state}`)}
                  </span>
                </td>
                <td>{now}</td>
              </tr>
            ))}
          </tbody>
        </table>

        <div className="bulk-actions">
          <span className="selected-count">{t('servers.selectedCount', { count: selectedServers.size })}</span>
          <div className="bulk-buttons">
            <button className="bulk-btn" onClick={() => handleBulkAction('start')} disabled={allRunning || selectedServers.size === 0}>
              {t('servers.actionStart')}
            </button>
            <button className="bulk-btn danger" onClick={() => handleBulkAction('shutdown')} disabled={allShutdown || selectedServers.size === 0}>
              {t('servers.actionShutdown')}
            </button>
            <button className="bulk-btn danger" onClick={() => handleBulkAction('forceShutdown')} disabled={selectedServers.size === 0}>
              {t('servers.actionForceShutdown')}
            </button>
          </div>
        </div>
          </>
      )}

      {showConfirmModal && (
        <div className="modal-overlay" onClick={closeConfirmModal}>
          <div className="modal" onClick={(e) => e.stopPropagation()}>
            <div className="modal-header">
              <h3>{t(`servers.confirm${pendingAction.charAt(0).toUpperCase() + pendingAction.slice(1)}`, { count: selectedServers.size })}</h3>
              <button className="modal-close" onClick={closeConfirmModal}>×</button>
            </div>
            <div className="modal-footer">
              <button className="refresh-btn" onClick={closeConfirmModal}>{t('common.close')}</button>
              <button className="refresh-btn primary" onClick={executeBulkAction}>{t(`servers.action${pendingAction.charAt(0).toUpperCase() + pendingAction.slice(1)}`)}</button>
            </div>
          </div>
        </div>
      )}

      {toast && (
        <div className={`toast toast-${toast.type}`} onClick={() => setToast(null)}>
          {toast.message}
        </div>
      )}
    </section>
  )
}