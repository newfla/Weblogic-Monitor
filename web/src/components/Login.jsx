import { useState } from 'react'
import { invoke } from '@tauri-apps/api/core'
import { useTranslation } from '@/i18n/useTranslation'

export default function Login({ onLogin }) {
  const { t, i18n, language } = useTranslation()
  const [host, setHost] = useState('')
  const [user, setUser] = useState('')
  const [password, setPassword] = useState('')
  const [error, setError] = useState('')
  const [loading, setLoading] = useState(false)

  const languages = [
    { code: 'en', label: 'English', flag: '🇺🇸' },
    { code: 'it', label: 'Italiano', flag: '🇮🇹' },
  ]

  const currentLang = languages.find((l) => l.code === language) || languages[0]

  const handleSubmit = async (e) => {
    e.preventDefault()
    setError('')
    setLoading(true)

    try {
      const result = await invoke('login', { host, user, password })
      if (result === 'ok') {
        onLogin(host, user, password)
      } else {
        setError(t('login.error', { error: 'Invalid credentials' }))
      }
    } catch (err) {
      setError(t('login.error', { error: String(err) }))
    } finally {
      setLoading(false)
    }
  }

  const handleLanguageChange = () => {
    i18n.changeLanguage(currentLang.code === 'en' ? 'it' : 'en')
  }

  return (
    <div className="login-view">
      <div className="login-card">
        <h1>{t('app.title')}</h1>
        <p className="subtitle">{t('login.title')}</p>
        <form onSubmit={handleSubmit}>
          <div className="field">
            <label htmlFor="host">{t('login.host')} (es. http://weblogic.mycompany.com:7001)</label>
            <input
              id="host"
              type="text"
              placeholder="http://weblogic.mycompany.com:7001"
              value={host}
              onChange={(e) => setHost(e.target.value)}
              required
            />
          </div>
          <div className="field">
            <label htmlFor="user">{t('login.user')}</label>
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
            <label htmlFor="password">{t('login.password')}</label>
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
            {loading ? t('common.loading') : t('login.submit')}
          </button>
          {error && <div className="error">{error}</div>}
        </form>
        <button
          className="login-lang-btn"
          onClick={handleLanguageChange}
          disabled={loading}
        >
          <span>{currentLang.flag}</span>
          <span>{currentLang.label}</span>
        </button>
      </div>
    </div>
  )
}