import React, { useState, useEffect } from 'react'
import { invoke } from '@tauri-apps/api/core'
import PieChart from './PieChart'
import { useTranslation } from '@/i18n/useTranslation'

export default function JmsQueuesView({ host, user, password }) {
  const { t } = useTranslation()
  const [queues, setQueues] = useState([])
  const [loading, setLoading] = useState(false)
  const [error, setError] = useState('')
  const [sortField, setSortField] = useState('name')
  const [sortAsc, setSortAsc] = useState(true)
  const [selectedQueue, setSelectedQueue] = useState(null)
  const [messagesLoading, setMessagesLoading] = useState(false)
  const [messagesError, setMessagesError] = useState('')
  const [messages, setMessages] = useState([])
  // Move messages state
  const [selectedMessageIds, setSelectedMessageIds] = useState(new Set())
  const [showMoveModal, setShowMoveModal] = useState(false)
  const [moveTargetQueue, setMoveTargetQueue] = useState(null)
  const [moveLoading, setMoveLoading] = useState(false)
  const [moveError, setMoveError] = useState('')
  const [movePerformed, setMovePerformed] = useState(false)

  useEffect(() => {
    loadQueues()
  }, [host, user, password])

  const loadQueues = async () => {
    setLoading(true)
    setError('')
    try {
      const result = await invoke('get_jms_queues', { host, user, password })
      setQueues(result)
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

  const queuesWithMessages = queues.filter((q) => q.messages_count > 0)
  const emptyQueuesCount = queues.filter((q) => q.messages_count === 0).length

  // Aggiunge uno stato derivato per il piechart (le code non hanno campo 'state')
  const queuesWithState = queues.map((q) => ({
    ...q,
    state: q.messages_count > 0 ? 'CON_MESSAGGI' : 'VUOTA',
  }))

  const sortedQueues = [...queuesWithMessages].sort((a, b) => {
    const va = sortField === 'name' ? a.name : sortField === 'server' ? a.server : a.messages_count
    const vb = sortField === 'name' ? b.name : sortField === 'server' ? b.server : b.messages_count
    if (va < vb) return sortAsc ? -1 : 1
    if (va > vb) return sortAsc ? 1 : -1
    return 0
  })

  const now = new Date().toLocaleString()

  const handleSelectQueue = (queue) => {
    setSelectedQueue(queue)
    setMessagesError('')
  }

  const handleBack = () => {
    if (movePerformed) {
      loadQueues()
      setMovePerformed(false)
    }
    setSelectedQueue(null)
    setMessagesError('')
  }

  const loadMessages = async () => {
    if (!selectedQueue) return
    setMessagesLoading(true)
    setMessagesError('')
    try {
      const result = await invoke('get_jms_messages', {
        host,
        user,
        password,
        queueName: selectedQueue.name,
        fullName: selectedQueue.full_name,
        physicalServer: selectedQueue.physical_server,
        jmsServer: selectedQueue.jms_server,
      })
      setMessages(result)
    } catch (err) {
      setMessagesError(String(err))
      setMessages([])
    } finally {
      setMessagesLoading(false)
    }
  }

  // Move messages handlers
  const toggleMessageSelection = (messageId) => {
    setSelectedMessageIds((prev) => {
      const next = new Set(prev)
      if (next.has(messageId)) {
        next.delete(messageId)
      } else {
        next.add(messageId)
      }
      return next
    })
  }

  const toggleSelectAll = () => {
    if (selectedMessageIds.size === messages.length) {
      setSelectedMessageIds(new Set())
    } else {
      setSelectedMessageIds(new Set(messages.map((m) => m.jms_message_id)))
    }
  }

  const handleMoveClick = () => {
    if (selectedMessageIds.size === 0) return
    // Trova code disponibili come target (escludi coda sorgente, stesso jms_server)
    const targetQueues = queues.filter(
      (q) => q.name !== selectedQueue.name && q.jms_server === selectedQueue.jms_server
    )
    if (targetQueues.length === 0) {
      alert(t('queues.noTargetQueues'))
      return
    }
    setMoveError('')
    setShowMoveModal(true)
  }

  const handleMoveConfirm = async () => {
    if (!moveTargetQueue || selectedMessageIds.size === 0) return
    setMoveLoading(true)
    setMoveError('')
    try {
      await invoke('move_jms_messages', {
        host,
        user,
        password,
        physicalServer: selectedQueue.physical_server,
        jmsServer: selectedQueue.jms_server,
        fullName: selectedQueue.full_name,
        queueName: selectedQueue.name,
        destinationId: moveTargetQueue.destination_id,
        messageIds: Array.from(selectedMessageIds),
      })
      // Successo
      setShowMoveModal(false)
      setSelectedMessageIds(new Set())
      setMoveTargetQueue(null)
      setMovePerformed(true)
      await loadMessages() // ricarica lista messaggi
    } catch (err) {
      setMoveError(String(err))
    } finally {
      setMoveLoading(false)
    }
  }

  const handleMoveCancel = () => {
    setShowMoveModal(false)
    setMoveTargetQueue(null)
    setMoveError('')
  }

  useEffect(() => {
    if (!selectedQueue) {
      setMessages([])
      return
    }
    loadMessages()
  }, [selectedQueue, host, user, password])

  // Move Modal component
  const MoveModal = ({
    isOpen,
    onClose,
    onConfirm,
    queues,
    sourceQueue,
    moveTargetQueue,
    setMoveTargetQueue,
    moveLoading,
    moveError,
  }) => {
    const { t: tModal } = useTranslation()
    if (!isOpen) return null

    // Filtra per stesso jms_server ed escludi sorgente
    const targetQueues = queues.filter(
      (q) => q.name !== sourceQueue.name && q.jms_server === sourceQueue.jms_server
    )

    const [searchTerm, setSearchTerm] = useState('')
    const [dropdownOpen, setDropdownOpen] = useState(false)

    // Filtra code in base al termine di ricerca (su name, destination_id, server)
    const filteredQueues = targetQueues.filter((q) =>
      q.name.toLowerCase().includes(searchTerm.toLowerCase()) ||
      q.destination_id.toLowerCase().includes(searchTerm.toLowerCase()) ||
      q.server.toLowerCase().includes(searchTerm.toLowerCase())
    )

    const handleOptionSelect = (queue) => {
      setMoveTargetQueue(queue)
      setSearchTerm(queue.name)
      setDropdownOpen(false)
    }

    return (
      <div className="modal-overlay" onClick={onClose}>
        <div className="modal" onClick={(e) => e.stopPropagation()}>
          <div className="modal-header">
            <h3>{tModal('queues.moveModalTitle', { count: selectedMessageIds.size })}</h3>
            <button className="modal-close" onClick={onClose}>
              ×
            </button>
          </div>
          <div className="modal-body">
            <p>{tModal('queues.from', { name: sourceQueue.name, server: sourceQueue.server })}</p>
            <p>{tModal('queues.to')}</p>
            <div className="searchable-select" style={{ position: 'relative' }}>
              <input
                type="text"
                value={moveTargetQueue ? moveTargetQueue.name : searchTerm}
                onChange={(e) => {
                  setSearchTerm(e.target.value)
                  setDropdownOpen(true)
                  if (!e.target.value) {
                    setMoveTargetQueue(null)
                  }
                }}
                onFocus={() => setDropdownOpen(true)}
                placeholder={tModal('queues.searchPlaceholder')}
                disabled={moveLoading}
                style={{ width: '100%', padding: '8px 12px', marginBottom: '8px', border: '1px solid #d1d5db', borderRadius: '6px', fontSize: '14px' }}
              />
              {dropdownOpen && searchTerm !== undefined && (
                <div className="searchable-select-dropdown" style={{ position: 'absolute', top: '100%', left: 0, right: 0, marginTop: '4px', maxHeight: '200px', overflowY: 'auto', background: 'white', border: '1px solid #d1d5db', borderRadius: '6px', boxShadow: '0 4px 6px -1px rgba(0,0,0,0.1)', zIndex: 1000 }}>
                  {filteredQueues.length === 0 ? (
                    <div style={{ padding: '12px', color: '#6b7280', fontSize: '13px', textAlign: 'center' }}>
                      {tModal('queues.noQueuesFound')}
                    </div>
                  ) : (
                    filteredQueues.map((q) => (
                      <div
                        key={q.destination_id}
                        onClick={() => handleOptionSelect(q)}
                        style={{ padding: '10px 12px', cursor: 'pointer', borderBottom: '1px solid #f3f4f6', background: moveTargetQueue?.destination_id === q.destination_id ? '#e0f2fe' : 'white' }}
                        onMouseEnter={(e) => e.target.style.background = '#f9fafb'}
                        onMouseLeave={(e) => e.target.style.background = moveTargetQueue?.destination_id === q.destination_id ? '#e0f2fe' : 'white'}
                      >
                        <div style={{ fontWeight: 500, color: '#1e293b' }}>{q.name}</div>
                        <div style={{ fontSize: '12px', color: '#6b7280' }}>
                          {q.server} • {q.messages_count} msg
                        </div>
                      </div>
                    ))
                  )}
                </div>
              )}
            </div>
            {moveError && <div className="error" style={{ marginBottom: '12px' }}>{moveError}</div>}
          </div>
          <div className="modal-footer" style={{ display: 'flex', justifyContent: 'flex-end', gap: '8px', marginTop: '16px', paddingTop: '16px', borderTop: '1px solid #e5e7eb' }}>
            <button className="refresh-btn" onClick={onClose} disabled={moveLoading}>
              {tModal('queues.cancel')}
            </button>
            <button
              className="refresh-btn primary"
              onClick={onConfirm}
              disabled={moveLoading || !moveTargetQueue}
            >
              {moveLoading ? tModal('queues.moving') : tModal('queues.confirmMove')}
            </button>
          </div>
        </div>
      </div>
    )
  }

  // ---- Vista dettaglio messaggi di una coda ----
  if (selectedQueue) {
    return (
      <section className="servers-view">
        <header className="section-header">
          <button className="refresh-btn" onClick={handleBack}>
            ← {t('queues.back')}
          </button>
          <h1>{t('queues.messagesTitle', { name: selectedQueue.name })}</h1>
        </header>

        {messagesError && <div className="error">{messagesError}</div>}

        {messagesLoading && <div className="loading">{t('common.loading')}</div>}

        {!messagesLoading && !messagesError && (
          <>
            <table className="servers-table">
              <thead>
                <tr>
                  <th style={{ width: '40px' }}>
                    {messages.length > 0 && (
                      <input
                        type="checkbox"
                        checked={(selectedMessageIds.size === messages.length) && (messages.length > 0)}
                        indeterminate={(selectedMessageIds.size > 0) && (selectedMessageIds.size < messages.length)}
                        onChange={toggleSelectAll}
                      ></input>
                    )}
                  </th>
                  <th>{t('queues.messageId')}</th>
                  <th>{t('queues.header')}</th>
                  <th>{t('queues.body')}</th>
                </tr>
              </thead>
              <tbody>
                {messages.length === 0 && (
                  <tr>
                    <td colSpan="4">{t('queues.noMessages')}</td>
                  </tr>
                )}
                {messages.map((m) => (
                  <tr key={m.jms_message_id}>
                    <td style={{ width: '40px' }}>
                      <input
                        type="checkbox"
                        checked={selectedMessageIds.has(m.jms_message_id)}
                        onChange={() => toggleMessageSelection(m.jms_message_id)}
                      ></input>
                    </td>
                    <td>
                      <span className="message-id">{m.jms_message_id}</span>
                    </td>
                    <td>
                      <details className="message-accordion">
                        <summary>{t('queues.showHeader')}</summary>
                        {m.error ? (
                          <div className="error">{m.error}</div>
                        ) : (
                          <pre className="message-body">{m.header ? JSON.stringify(JSON.parse(m.header), null, 2) : t('queues.noHeader')}</pre>
                        )}
                      </details>
                    </td>
                    <td>
                      <details className="message-accordion">
                        <summary>{t('queues.showBody')}</summary>
                        {m.error ? (
                          <div className="error">{m.error}</div>
                        ) : (
                          <pre className="message-body">{m.body || t('queues.noBody')}</pre>
                        )}
                      </details>
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>

            {/* Move button (always visible, disabled when 0 selected) */}
            <div className="move-actions" style={{ marginTop: '16px', display: 'flex', gap: '8px', justifyContent: 'flex-end' }}>
              <button
                className="refresh-btn"
                onClick={handleMoveClick}
                disabled={moveLoading || selectedMessageIds.size === 0}
              >
                {t('queues.moveSelected', { count: selectedMessageIds.size })}
              </button>
            </div>

            {/* 10k limit notice */}
            {messages.length >= 10000 && (
              <p style={{ marginTop: '12px', padding: '8px', background: '#fef3c7', border: '1px solid #fcd34d', borderRadius: '4px', fontSize: '0.875rem', color: '#92400e' }}>
                ⚠ {t('queues.limitNotice')}
              </p>
            )}
          </>)}
        {/* Move Modal */}
        <MoveModal
          isOpen={showMoveModal}
          onClose={handleMoveCancel}
          onConfirm={handleMoveConfirm}
          queues={queues}
          sourceQueue={selectedQueue}
          moveTargetQueue={moveTargetQueue}
          setMoveTargetQueue={setMoveTargetQueue}
          moveLoading={moveLoading}
          moveError={moveError}
        />
      </section>
    )
  }

  // ---- Vista lista code ----
  return (
    <section className="servers-view">
      <header className="section-header">
        <h1>{t('queues.title')}</h1>
        <button className="refresh-btn" onClick={loadQueues}>
          {t('queues.refresh')}
        </button>
      </header>

      <PieChart
        servers={queuesWithState}
        label={t('queues.pieChart.label')}
        title={t('queues.pieChart.title')}
        loading={loading}
      />

      {error && <div className="error">{error}</div>}

      {loading && <div className="loading">{t('common.loading')}</div>}

      {!loading && !error && (
        <div className="queues-list-wrapper">
          <p className="queue-summary">
            {queues.length} {t('queues.total')} • {queuesWithMessages.length} {t('queues.withMessages')} • {emptyQueuesCount} {t('queues.empty')}
          </p>

          <table className="servers-table">
            <thead>
              <tr>
                <th
                  onClick={() => handleSort('name')}
                  className={`sortable ${sortField === 'name' ? 'sorted' : ''}`}
                >
                  {t('queues.name')} {sortField === 'name' ? (sortAsc ? '▲' : '▼') : '↕'}
                </th>
                <th
                  onClick={() => handleSort('server')}
                  className={`sortable ${sortField === 'server' ? 'sorted' : ''}`}
                >
                  {t('queues.server')} {sortField === 'server' ? (sortAsc ? '▲' : '▼') : '↕'}
                </th>
                <th
                  onClick={() => handleSort('messages_count')}
                  className={`sortable ${sortField === 'messages_count' ? 'sorted' : ''}`}
                >
                  {t('queues.messages')} {sortField === 'messages_count' ? (sortAsc ? '▲' : '▼') : '↕'}
                </th>
                <th>{t('queues.updated')}</th>
              </tr>
            </thead>
            <tbody>
              {sortedQueues.length === 0 && (
                <tr>
                  <td colSpan="4">{t('queues.noQueuesWithMessages')}</td>
                </tr>
              )}
              {sortedQueues.map((q) => (
                <tr
                  key={`${q.name}__${q.server}`}
                  onClick={() => handleSelectQueue(q)}
                  className="queue-row clickable"
                >
                  <td>{q.name}</td>
                  <td>{q.server}</td>
                  <td>{q.messages_count}</td>
                  <td>{now}</td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      )}
    </section>
  )
}