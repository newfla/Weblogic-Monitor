import { useTranslation } from '@/i18n/useTranslation'

const languages = [
  { code: 'en', label: 'English', flag: '🇺🇸' },
  { code: 'it', label: 'Italiano', flag: '🇮🇹' },
]

export default function LanguageSelector({ className = '', style = {} }) {
  const { i18n, language } = useTranslation()
  const current = languages.find((l) => l.code === language) || languages[0]

  return (
    <div className={`language-selector ${className}`} style={{ position: 'relative', marginTop: '8px', ...style }}>
      <button
        className="lang-trigger"
        onClick={() => i18n.changeLanguage(current.code === 'en' ? 'it' : 'en')}
        style={{
          display: 'flex',
          alignItems: 'center',
          gap: 8,
          padding: '8px 12px',
          background: 'transparent',
          border: '1px solid #334155',
          color: '#cbd5e1',
          borderRadius: 6,
          cursor: 'pointer',
          width: '100%',
          textAlign: 'left',
        }}
      >
        <span>{current.flag}</span>
        <span>{current.label}</span>
      </button>
    </div>
  )
}