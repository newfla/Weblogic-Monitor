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
  const center = 100

  // Parti dall'alto (-90 gradi = -PI/2 in SVG)
  let startAngle = -Math.PI / 2
  const slices = states.map(([state, count]) => {
    const percent = ((count / total) * 100).toFixed(0)
    const sweepAngle = (count / total) * 2 * Math.PI
    const endAngle = startAngle + sweepAngle
    const largeArc = sweepAngle > Math.PI ? 1 : 0

    const x1 = center + radius * Math.cos(startAngle)
    const y1 = center + radius * Math.sin(startAngle)
    const x2 = center + radius * Math.cos(endAngle)
    const y2 = center + radius * Math.sin(endAngle)

    // Path del settore: centro -> inizio arco -> arco -> ritorno al centro
    const d = `M ${center} ${center} L ${x1} ${y1} A ${radius} ${radius} 0 ${largeArc} 1 ${x2} ${y2} Z`

    startAngle = endAngle

    return {
      state,
      count,
      percent,
      color: colors[state.toUpperCase()] || '#94a3b8',
      d,
    }
  })

  return (
    <div className="pie-chart-container">
      <h3 className="pie-chart-title">{title}</h3>
      <div className="pie-chart-wrapper">
        <svg className="pie-chart" viewBox="0 0 200 200">
          {/* Settori colorati (concatenati, nessun buco) */}
          {slices.map((slice, i) => (
            <React.Fragment key={i}>
              {slice.isFullCircle ? (
                <circle
                  cx={center}
                  cy={center}
                  r={radius}
                  fill={slice.color}
                  stroke="#ffffff"
                  strokeWidth="2"
                />
              ) : (
                <path
                  d={slice.d}
                  fill={slice.color}
                  stroke="#ffffff"
                  strokeWidth="2"
                />
              )}
            </React.Fragment>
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
