import { useState, useEffect } from 'react'
import { invoke } from '@tauri-apps/api/core'
import Login from './components/Login'
import Sidebar from './components/Sidebar'
import ServerList from './components/ServerList'

function App() {
  const [isLoggedIn, setIsLoggedIn] = useState(false)
  const [currentHost, setCurrentHost] = useState('')
  const [currentUser, setCurrentUser] = useState('')
  const [currentPassword, setCurrentPassword] = useState('')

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
          />
          <div className="content">
            <ServerList
              host={currentHost}
              user={currentUser}
              password={currentPassword}
            />
          </div>
        </div>
      )}
    </div>
  )
}

export default App
