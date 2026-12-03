import { useState } from 'react'
import { invoke } from '@tauri-apps/api/core'

export default function Login({ onLogin }) {
  const [host, setHost] = useState('')
  const [user, setUser] = useState('')
  const [password, setPassword] = useState('')
  const [error, setError] = useState('')
  const [loading, setLoading] = useState(false)

  const handleSubmit = async (e) => {
    e.preventDefault()
    setError('')
    setLoading(true)

    try {
      const result = await invoke('login', { host, user, password })
      if (result === 'ok') {
        onLogin(host, user, password)
      } else {
        setError('Credenziali non valide')
      }
    } catch (err) {
      setError(String(err))
    } finally {
      setLoading(false)
    }
  }

  return (
    <div className="login-view">
      <div className="login-card">
        <h1>WebLogic Monitor</h1>
        <p className="subtitle">Accesso ad WebLogic Admin Server</p>
        <form onSubmit={handleSubmit}>
          <div className="field">
            <label htmlFor="host">Host (es. http://weblogic.miaazienda.it:7001)</label>
            <input
              id="host"
              type="text"
              placeholder="http://weblogic.miaazienda.it:7001"
              value={host}
              onChange={(e) => setHost(e.target.value)}
              required
            />
          </div>
          <div className="field">
            <label htmlFor="user">Utente</label>
            <input
              id="user"
              type="text"
              placeholder="weblogic"
              value={user}
              onChange={(e) => setUser(e.target.value)}
              required
            />
          </div>
          <div className="field">
            <label htmlFor="password">Password</label>
            <input
              id="password"
              type="password"
              placeholder="••••••••"
              value={password}
              onChange={(e) => setPassword(e.target.value)}
              required
            />
          </div>
          <button type="submit" disabled={loading}>
            {loading ? 'Connessione in corso...' : 'Connetti'}
          </button>
          {error && <div className="error">{error}</div>}
        </form>
      </div>
    </div>
  )
}
