import { useState, useEffect } from 'react'
import { invoke } from '@tauri-apps/api/core'
import { useTranslation } from '@/i18n/useTranslation'

const languages = [
  { code: 'en', label: 'English', flag: '🇺🇸' },
  { code: 'it', label: 'Italiano', flag: '🇮🇹' },
]

const defaultSettings = {
  messages_max_count: 10000,
  messages_move_timeout_sec: 30,
  shutdown_timeout_sec: 30,
  http_get_timeout_sec: 10,
  http_post_timeout_sec: 15,
}

const sections = [
  {
    id: 'messages',
    titleKey: 'settings.sections.messages',
    fields: [
      {
        key: 'messages_max_count',
        labelKey: 'settings.messagesMaxCount',
        descKey: 'settings.messagesMaxCountDesc',
        type: 'number',
        min: 1,
        defaultValue: defaultSettings.messages_max_count,
      },
      {
        key: 'messages_move_timeout_sec',
        labelKey: 'settings.messagesMoveTimeout',
        descKey: 'settings.messagesMoveTimeoutDesc',
        type: 'number',
        min: 1,
        defaultValue: defaultSettings.messages_move_timeout_sec,
      },
    ],
  },
  {
    id: 'serverShutdown',
    titleKey: 'settings.sections.serverShutdown',
    fields: [
      {
        key: 'shutdown_timeout_sec',
        labelKey: 'settings.shutdownTimeout',
        descKey: 'settings.shutdownTimeoutDesc',
        type: 'number',
        min: 1,
        defaultValue: defaultSettings.shutdown_timeout_sec,
      },
    ],
  },
  {
    id: 'generalTimeouts',
    titleKey: 'settings.sections.generalTimeouts',
    fields: [
      {
        key: 'http_get_timeout_sec',
        labelKey: 'settings.httpGetTimeout',
        descKey: 'settings.httpGetTimeoutDesc',
        type: 'number',
        min: 1,
        defaultValue: defaultSettings.http_get_timeout_sec,
      },
      {
        key: 'http_post_timeout_sec',
        labelKey: 'settings.httpPostTimeout',
        descKey: 'settings.httpPostTimeoutDesc',
        type: 'number',
        min: 1,
        defaultValue: defaultSettings.http_post_timeout_sec,
      },
    ],
  },
]

export default function Settings() {
  const { t, i18n, language } = useTranslation()
  const [isResetting, setIsResetting] = useState(false)
  const [showResetModal, setShowResetModal] = useState(false)
  const [expandedSections, setExpandedSections] = useState({
    language: true,
    messages: true,
    serverShutdown: true,
    generalTimeouts: true,
  })
  const [settings, setSettings] = useState(defaultSettings)
  const [isLoading, setIsLoading] = useState(true)

  const currentLang = languages.find((l) => l.code === language) || languages[0]

  // Load settings on mount
  useEffect(() => {
    const loadSettings = async () => {
      try {
        const userSettings = await invoke('get_settings_user')
        setSettings((prev) => ({ ...prev, ...userSettings }))
      } catch (err) {
        console.error('Failed to load settings:', err)
      } finally {
        setIsLoading(false)
      }
    }
    loadSettings()
  }, [])

  const handleLanguageChange = async (newLangCode) => {
    try {
      await i18n.changeLanguage(newLangCode)
      await invoke('save_settings_user', { settings: { language: newLangCode } })
    } catch (err) {
      console.error('Failed to save language setting:', err)
      await i18n.changeLanguage(language)
    }
  }

  const handleSettingChange = async (key, value) => {
    const numValue = parseInt(value, 10)
    if (isNaN(numValue)) return

    const newSettings = { ...settings, [key]: numValue }
    setSettings(newSettings)

    try {
      await invoke('save_settings_user', { settings: newSettings })
    } catch (err) {
      console.error('Failed to save setting:', err)
      setSettings(settings) // Revert on error
    }
  }

  const handleResetClick = () => {
    setShowResetModal(true)
  }

  const handleResetConfirm = async () => {
    setShowResetModal(false)
    setIsResetting(true)
    try {
      await invoke('reset_settings_user')
      await i18n.changeLanguage('en')
      // Reload settings from backend after reset to ensure consistency
      const userSettings = await invoke('get_settings_user')
      setSettings(userSettings)
    } catch (err) {
      console.error('Failed to reset settings:', err)
      alert(t('common.error') + ': ' + err)
      setSettings(defaultSettings) // Fallback to defaults on error
    } finally {
      setIsResetting(false)
    }
  }

  const handleResetCancel = () => {
    setShowResetModal(false)
  }

  const toggleSection = (sectionId) => {
    setExpandedSections((prev) => ({
      ...prev,
      [sectionId]: !prev[sectionId],
    }))
  }

  if (isLoading) {
    return (
      <div className="settings-view">
        <div className="section-header">
          <h1>{t('settings.title')}</h1>
        </div>
        <div className="settings-card">
          <div className="loading">{t('common.loading')}</div>
        </div>
      </div>
    )
  }

  return (
    <div className="settings-view">
      <div className="section-header">
        <h1>{t('settings.title')}</h1>
        <button
          className="refresh-btn"
          onClick={handleResetClick}
          disabled={isResetting}
        >
          {isResetting ? t('common.loading') : t('settings.reset')}
        </button>
      </div>

      {/* Language Card */}
      <div className="settings-section-card">
        <div
          className="settings-section-header"
          onClick={() => toggleSection('language')}
        >
          <h3 className="settings-section-title">{t('settings.language')}</h3>
          <span className="settings-section-chevron" />
        </div>
        <div
          className={`settings-section-content ${expandedSections.language ? 'expanded' : 'collapsed'}`}
        >
          <div className="settings-field">
            <label className="settings-field-label" htmlFor="language-select">
              {t('settings.language')}
            </label>
            <select
              id="language-select"
              className="settings-input"
              value={currentLang.code}
              onChange={(e) => handleLanguageChange(e.target.value)}
            >
              {languages.map((lang) => (
                <option key={lang.code} value={lang.code}>
                  {lang.flag} {lang.label}
                </option>
              ))}
            </select>
          </div>
        </div>
      </div>

      {/* API Settings Sections */}
      {sections.map((section) => (
        <div key={section.id} className="settings-section-card">
          <div
            className="settings-section-header"
            onClick={() => toggleSection(section.id)}
          >
            <h3 className="settings-section-title">{t(section.titleKey)}</h3>
            <span className="settings-section-chevron" />
          </div>
          <div
            className={`settings-section-content ${expandedSections[section.id] ? 'expanded' : 'collapsed'}`}
          >
            {section.fields.map((field) => (
              <div key={field.key} className="settings-field">
                <label className="settings-field-label" htmlFor={field.key}>
                  {t(field.labelKey)}
                  <span className="tooltip-wrapper">
                    <span className="tooltip-icon">ⓘ</span>
                    <span className="tooltip-content">
                      {t(field.descKey)} <br />
                      <strong>{t('common.default')}: {field.defaultValue}</strong>
                    </span>
                  </span>
                </label>
                <input
                  type={field.type}
                  id={field.key}
                  className="settings-input"
                  value={settings[field.key] ?? field.defaultValue}
                  onChange={(e) => handleSettingChange(field.key, e.target.value)}
                  min={field.min}
                />
              </div>
            ))}
          </div>
        </div>
      ))}

      {/* Reset Modal */}
      {showResetModal && (
        <div className="modal-overlay" onClick={handleResetCancel}>
          <div className="modal" onClick={(e) => e.stopPropagation()}>
            <div className="modal-header">
              <h3>{t('settings.reset')}</h3>
            </div>
            <p>{t('settings.resetConfirm')}</p>
            <div className="modal-footer">
              <button className="refresh-btn" onClick={handleResetCancel}>
                {t('common.cancel')}
              </button>
              <button className="refresh-btn primary" onClick={handleResetConfirm} disabled={isResetting}>
                {isResetting ? t('common.loading') : t('settings.reset')}
              </button>
            </div>
          </div>
        </div>
      )}
    </div>
  )
}