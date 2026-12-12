import { useState } from 'react'
import { invoke } from '@tauri-apps/api/core'
import Login from './components/Login'
import Sidebar from './components/Sidebar'
import ServerList from './components/ServerList'
import BridgeList from './components/BridgeList'
import JmsQueuesView from './components/JmsQueuesView'
import Settings from './components/Settings'
import { useTranslation } from '@/i18n/useTranslation'

const DEFAULT_SIDEBAR_WIDTH = 260
const MIN_SIDEBAR_WIDTH = 200
const MAX_SIDEBAR_WIDTH = 500
const COLLAPSED_SIDEBAR_WIDTH = 64

function App() {
  const { t, i18n } = useTranslation()
  const [isLoggedIn, setIsLoggedIn] = useState(false)
  const [currentHost, setCurrentHost] = useState('')
  const [currentUser, setCurrentUser] = useState('')
  const [currentPassword, setCurrentPassword] = useState('')
  const [sidebarCollapsed, setSidebarCollapsed] = useState(false)
  const [sidebarWidth, setSidebarWidth] = useState(DEFAULT_SIDEBAR_WIDTH)
  const [activeView, setActiveView] = useState('servers')

  const handleLogin = async (host, user, password) => {
    try {
      const result = await invoke('login', { host, user, password })
      if (result === 'ok') {
        setCurrentHost(host)
        setCurrentUser(user)
        setCurrentPassword(password)
        setIsLoggedIn(true)
        // Load user settings and apply language
        try {
          const settings = await invoke('get_settings_user')
          if (settings.language && settings.language !== i18n.language) {
            await i18n.changeLanguage(settings.language)
          }
        } catch (err) {
          console.warn('Failed to load user settings:', err)
        }
      } else {
        alert(t('login.error', { error: result }))
      }
    } catch (err) {
      alert(t('login.error', { error: String(err) }))
    }
  }

  const handleLogout = () => {
    setCurrentHost('')
    setCurrentUser('')
    setCurrentPassword('')
    setIsLoggedIn(false)
  }

  const toggleSidebar = () => {
    setSidebarCollapsed((prev) => !prev)
  }

  const handleViewChange = (view) => {
    setActiveView(view)
  }

  const handleSidebarResize = (width) => {
    setSidebarCollapsed(false)
    setSidebarWidth(width)
  }

  const effectiveSidebarWidth = sidebarCollapsed
    ? COLLAPSED_SIDEBAR_WIDTH
    : sidebarWidth

  let content
  if (activeView === 'servers') {
    content = (
      <ServerList
        host={currentHost}
        user={currentUser}
        password={currentPassword}
      />
    )
  } else if (activeView === 'bridges') {
    content = (
      <BridgeList
        host={currentHost}
        user={currentUser}
        password={currentPassword}
      />
    )
  } else if (activeView === 'settings') {
    content = <Settings />
  } else {
    content = (
      <JmsQueuesView
        host={currentHost}
        user={currentUser}
        password={currentPassword}
      />
    )
  }

  return (
    <div className="app">
      {!isLoggedIn ? (
        <Login onLogin={handleLogin} />
      ) : (
        <div className="main-layout">
          <Sidebar
            user={currentUser}
            host={currentHost}
            onLogout={handleLogout}
            collapsed={sidebarCollapsed}
            width={effectiveSidebarWidth}
            onToggle={toggleSidebar}
            onResize={handleSidebarResize}
            activeView={activeView}
            onViewChange={handleViewChange}
          />
          <div className="content">{content}</div>
        </div>
      )}
    </div>
  )
}

export default App