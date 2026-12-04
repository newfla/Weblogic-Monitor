export default function PieChart({ servers, label = 'server', title = 'Stato Server' }) {
  // Raggruppa per stato
  const counts = {}
  for (const s of servers) {
    counts[s.state] = (counts[s.state] || 0) + 1
  }

  const total = servers.length
  if (total === 0) {
    return (
      <div className="pie-chart-container">
        <div className="pie-chart-empty">Nessun {label} da visualizzare</div>
      </div>
    )
  }

  const states = Object.entries(counts)
  const colors = {
    RUNNING: '#10b981',
    ACTIVE: '#10b981',
    VUOTA: '#10b981',
    SHUTDOWN: '#ef4444',
    STARTING: '#f59e0b',
    STOPPING: '#f59e0b',
    CON_MESSAGGI: '#f59e0b',
    UNKNOWN: '#94a3b8',
  }

  const radius = 80
  const circumference = 2 * Math.PI * radius // ~502.65
  const center = 100

  // Parti dall'alto (-90 gradi in SVG)
  const startOffset = -circumference / 4

  const slices = states.map(([state, count]) => {
    const percent = ((count / total) * 100).toFixed(0)
    // Sovrapposizione leggera con singolo stato: chiude visivamente il cerchio
    // mantenendo il capo arrotondato (round) piacevole.
    const dasharray = states.length === 1
      ? `${(circumference + 2).toFixed(2)}, ${circumference.toFixed(2)}`
      : `${((count / total) * circumference).toFixed(2)}, ${circumference.toFixed(2)}`

    return {
      state,
      count,
      percent,
      color: colors[state.toUpperCase()] || '#94a3b8',
      dasharray,
    }
  })

  return (
    <div className="pie-chart-container">
      <h3 className="pie-chart-title">{title}</h3>
      <div className="pie-chart-wrapper">
        <svg className="pie-chart" viewBox="0 0 200 200">
          {/* Anello di fondo (riferimento, mostrato solo se c'è spazio vuoto) */}
          {states.reduce((acc, [, count]) => acc + count, 0) < total && (
            <circle
              cx={center}
              cy={center}
              r={radius}
              fill="none"
              stroke="#e5e7eb"
              strokeWidth="16"
              strokeLinecap="round"
            />
          )}
          {/* Fette colorate */}
          {slices.map((slice, i) => (
            <circle
              key={i}
              cx={center}
              cy={center}
              r={radius}
              fill="none"
              stroke={slice.color}
              strokeWidth="16"
              strokeLinecap="round"
              strokeDasharray={slice.dasharray}
              strokeDashoffset={startOffset}
              transform={`rotate(-90 ${center} ${center})`}
            />
          ))}
          {/* Cerchio bianco al centro per effetto ciambella */}
          <circle cx={center} cy={center} r="40" fill="#ffffff" className="pie-center" />
          <text
            x={center}
            y={center + 5}
            textAnchor="middle"
            fontSize="16"
            fontWeight="bold"
            fill="#1a1a1a"
          >
            {total}
          </text>
          <text
            x={center}
            y={center + 22}
            textAnchor="middle"
            fontSize="11"
            fill="#6b7280"
          >
            {label}
          </text>
        </svg>

        <div className="pie-legend">
          {slices.map((slice, i) => (
            <div key={i} className="legend-item">
              <span
                className="legend-color"
                style={{ backgroundColor: slice.color }}
              />
              <span className="legend-label">{slice.state.replace(/_/g, ' ')}</span>
              <span className="legend-value">{slice.count} ({slice.percent}%)</span>
            </div>
          ))}
        </div>
      </div>
    </div>
  )
}
