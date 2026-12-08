import { useState, useEffect, useRef } from 'react'
import { useTranslation } from '@/i18n/useTranslation'
import LanguageSelector from './LanguageSelector'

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
  const { t } = useTranslation()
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
        aria-label={t('sidebar.collapse')}
      >
        {collapsed ? '≡' : '✕'}
      </button>

      <div className="sidebar-content">
        <div className="brand">
          {!collapsed && t('app.title')}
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
                {!collapsed && t('sidebar.servers')}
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
                {!collapsed && t('sidebar.bridges')}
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
                {!collapsed && t('sidebar.queues')}
                {collapsed && 'J'}
              </a>
            </li>
          </ul>
        </nav>
        {!collapsed && (
          <div className="user-info">
            {t('sidebar.user')} <strong>{user}</strong> {t('sidebar.host')} <strong>{host}</strong>
          </div>
        )}
        {!collapsed && (
          <div style={{ display: 'flex', flexDirection: 'column', gap: '8px' }}>
            <LanguageSelector />
            <button className="logout-btn" onClick={onLogout} style={{ width: '100%' }}>
              {t('sidebar.logout')}
            </button>
          </div>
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