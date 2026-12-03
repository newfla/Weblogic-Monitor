import { useState, useEffect } from 'react'
import { invoke } from '@tauri-apps/api/core'
import Login from './components/Login'
import Sidebar from './components/Sidebar'
import ServerList from './components/ServerList'
import BridgeList from './components/BridgeList'

const DEFAULT_SIDEBAR_WIDTH = 260
const MIN_SIDEBAR_WIDTH = 200
const MAX_SIDEBAR_WIDTH = 500
const COLLAPSED_SIDEBAR_WIDTH = 64

function App() {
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
      } else {
        alert('Login fallito: ' + result)
      }
    } catch (err) {
      alert('Errore di connessione: ' + String(err))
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
          <div className="content">
{activeView === 'servers' ? (
              <ServerList
                host={currentHost}
                user={currentUser}
                password={currentPassword}
              />
            ) : (
              <BridgeList
                host={currentHost}
                user={currentUser}
                password={currentPassword}
              />
            )}
          </div>
        </div>
      )}
    </div>
  )
}

export default App
