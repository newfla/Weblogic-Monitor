import { useState, useEffect, useRef } from 'react'

const MIN_SIDEBAR_WIDTH = 200
const MAX_SIDEBAR_WIDTH = 500
const COLLAPSED_SIDEBAR_WIDTH = 64

export default function Sidebar({
  user,
  host,
  onLogout,
  collapsed,
  width,
  onToggle,
  onResize,
  activeView,
  onViewChange,
}) {
  const [isResizing, setIsResizing] = useState(false)
  const handleRef = useRef(null)

  useEffect(() => {
    if (!isResizing) return

    const handleMouseMove = (e) => {
      const rect = handleRef.current.getBoundingClientRect()
      const newWidth = width + (e.clientX - rect.left)
      const clamped = Math.min(Math.max(newWidth, MIN_SIDEBAR_WIDTH), MAX_SIDEBAR_WIDTH)
      onResize(clamped)
    }

    const handleMouseUp = () => {
      setIsResizing(false)
      window.removeEventListener('mousemove', handleMouseMove)
      window.removeEventListener('mouseup', handleMouseUp)
    }

    window.addEventListener('mousemove', handleMouseMove)
    window.addEventListener('mouseup', handleMouseUp)

    return () => {
      window.removeEventListener('mousemove', handleMouseMove)
      window.removeEventListener('mouseup', handleMouseUp)
    }
  }, [isResizing, width, onResize])

  const handleMouseDown = (e) => {
    e.preventDefault()
    setIsResizing(true)
  }

  const sidebarStyle = {
    width: collapsed ? COLLAPSED_SIDEBAR_WIDTH : width,
    transition: isResizing ? 'none' : 'width 0.2s ease',
  }

  return (
    <aside
      className={`sidebar ${collapsed ? 'collapsed-text' : ''}`}
      style={sidebarStyle}
    >
      {/* Hamburger toggle */}
      <button
        className="hamburger"
        onClick={onToggle}
        aria-label="Apri/chiudi menu"
      >
        {collapsed ? '≡' : '✕'}
      </button>

      <div className="sidebar-content">
        <div className="brand">
          {!collapsed && 'WebLogic Monitor'}
        </div>
        <nav>
          <ul>
            <li>
              <a
                href="#"
                className={`nav-link ${activeView === 'servers' ? 'active' : ''}`}
                onClick={(e) => {
                  e.preventDefault()
                  onViewChange('servers')
                }}
              >
                {!collapsed && 'Stato Server'}
                {collapsed && 'S'}
              </a>
            </li>
            <li>
              <a
                href="#"
                className={`nav-link ${activeView === 'bridges' ? 'active' : ''}`}
                onClick={(e) => {
                  e.preventDefault()
                  onViewChange('bridges')
                }}
              >
                {!collapsed && 'Stato Bridge'}
                {collapsed && 'B'}
              </a>
            </li>
            <li>
              <a
                href="#"
                className={`nav-link ${activeView === 'jmsQueues' ? 'active' : ''}`}
                onClick={(e) => {
                  e.preventDefault()
                  onViewChange('jmsQueues')
                }}
              >
                {!collapsed && 'Stato Code JMS'}
                {collapsed && 'J'}
              </a>
            </li>
          </ul>
        </nav>
        {!collapsed && (
          <div className="user-info">
            Connesso come <strong>{user}</strong> su <strong>{host}</strong>
          </div>
        )}
        {!collapsed && (
          <button className="logout-btn" onClick={onLogout}>
            Esci
          </button>
        )}
      </div>

      {/* Resize handle */}
      <div
        className={`resize-handle ${isResizing ? 'is-resizing' : ''}`}
        ref={handleRef}
        onMouseDown={handleMouseDown}
      />
    </aside>
  )
}
