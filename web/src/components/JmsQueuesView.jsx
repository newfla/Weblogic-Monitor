import React, { useState, useEffect } from 'react'
import { invoke } from '@tauri-apps/api/core'
import PieChart from './PieChart'

export default function JmsQueuesView({ host, user, password }) {
  const [queues, setQueues] = useState([])
  const [loading, setLoading] = useState(false)
  const [error, setError] = useState('')
  const [sortField, setSortField] = useState('name')
  const [sortAsc, setSortAsc] = useState(true)
  const [selectedQueue, setSelectedQueue] = useState(null)
  const [messagesLoading, setMessagesLoading] = useState(false)
  const [messagesError, setMessagesError] = useState('')
  const [messages, setMessages] = useState([])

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

  const now = new Date().toLocaleString('it-IT')

  const handleSelectQueue = (queue) => {
    setSelectedQueue(queue)
    setMessagesError('')
  }

  const handleBack = () => {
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

  useEffect(() => {
    if (!selectedQueue) {
      setMessages([])
      return
    }
    loadMessages()
  }, [selectedQueue, host, user, password])

  // ---- Vista dettaglio messaggi di una coda ----
  if (selectedQueue) {
    return (
      <section className="servers-view">
        <header className="section-header">
          <button className="refresh-btn" onClick={handleBack}>
            ← Indietro
          </button>
          <h1>Messaggi in coda: {selectedQueue.name}</h1>
        </header>

        {messagesError && <div className="error">{messagesError}</div>}

        {messagesLoading && <div className="loading">Caricamento messaggi...</div>}

        {!messagesLoading && !messagesError && (
          <table className="servers-table">
            <thead>
              <tr>
                <th>JMS Message ID</th>
                <th>Header</th>
                <th>Corpo messaggio</th>
              </tr>
            </thead>
            <tbody>
              {messages.length === 0 && (
                <tr>
                  <td colSpan="2">Nessun messaggio non consumato trovato.</td>
                </tr>
              )}
              {messages.map((m) => (
                <tr key={m.jms_message_id}>
                  <td>
                    <span className="message-id">{m.jms_message_id}</span>
                  </td>
                  <td>
                    <details className="message-accordion">
                      <summary>Mostra header</summary>
                      {m.error ? (
                        <div className="error">{m.error}</div>
                      ) : (
                        <pre className="message-body">{m.header ? JSON.stringify(JSON.parse(m.header), null, 2) : 'Nessun header'}</pre>
                      )}
                    </details>
                  </td>
                  <td>
                    <details className="message-accordion">
                      <summary>Mostra corpo messaggio</summary>
                      {m.error ? (
                        <div className="error">{m.error}</div>
                      ) : (
                        <pre className="message-body">{m.body}</pre>
                      )}
                    </details>
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        )}
      </section>
    )
  }

  // ---- Vista lista code ----
  return (
    <section className="servers-view">
      <header className="section-header">
        <h1>Stato Code JMS</h1>
        <button className="refresh-btn" onClick={loadQueues}>
          Aggiorna
        </button>
      </header>

      <PieChart
        servers={queuesWithState}
        label="coda"
        title="Code JMS"
      />

      {error && <div className="error">{error}</div>}

      {loading && <div className="loading">Caricamento code JMS...</div>}

      {!loading && !error && (
        <div className="queues-list-wrapper">
          <p className="queue-summary">
            {queues.length} code totali • {queuesWithMessages.length} con messaggi non consumati • {emptyQueuesCount} vuote
          </p>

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
                  onClick={() => handleSort('server')}
                  className={`sortable ${sortField === 'server' ? 'sorted' : ''}`}
                >
                  Server {sortField === 'server' ? (sortAsc ? '▲' : '▼') : '↕'}
                </th>
                <th
                  onClick={() => handleSort('messages_count')}
                  className={`sortable ${sortField === 'messages_count' ? 'sorted' : ''}`}
                >
                  Messaggi {sortField === 'messages_count' ? (sortAsc ? '▲' : '▼') : '↕'}
                </th>
                <th>Aggiornamento</th>
              </tr>
            </thead>
            <tbody>
              {sortedQueues.length === 0 && (
                <tr>
                  <td colSpan="4">Nessuna coda con messaggi non consumati.</td>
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
