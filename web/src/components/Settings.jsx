import { useState } from 'react'
import { invoke } from '@tauri-apps/api/core'
import { useTranslation } from '@/i18n/useTranslation'

const languages = [
  { code: 'en', label: 'English', flag: '🇺🇸' },
  { code: 'it', label: 'Italiano', flag: '🇮🇹' },
]

export default function Settings() {
  const { t, i18n, language } = useTranslation()
  const [isResetting, setIsResetting] = useState(false)
  const [showResetModal, setShowResetModal] = useState(false)

  const currentLang = languages.find((l) => l.code === language) || languages[0]

  const handleLanguageChange = async (newLangCode) => {
    try {
      await i18n.changeLanguage(newLangCode)
      await invoke('save_settings_user', { settings: { language: newLangCode } })
    } catch (err) {
      console.error('Failed to save language setting:', err)
      // Revert on error
      await i18n.changeLanguage(language)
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
    } catch (err) {
      console.error('Failed to reset settings:', err)
      alert(t('common.error') + ': ' + err)
    } finally {
      setIsResetting(false)
    }
  }

  const handleResetCancel = () => {
    setShowResetModal(false)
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

      <div className="settings-card">
        <div className="settings-section">
          <label className="settings-label" htmlFor="language-select">
            {t('settings.language')}
          </label>
          <select
            id="language-select"
            className="settings-select"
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