export default function PieChart({ servers }) {
  // Raggruppa per stato
  const counts = {}
  for (const s of servers) {
    counts[s.state] = (counts[s.state] || 0) + 1
  }

  const total = servers.length
  if (total === 0) {
    return (
      <div className="pie-chart-container">
        <div className="pie-chart-empty">Nessun server da visualizzare</div>
      </div>
    )
  }

  const states = Object.entries(counts)
  const colors = {
    RUNNING: '#10b981',
    SHUTDOWN: '#ef4444',
    STARTING: '#f59e0b',
    STOPPING: '#f59e0b',
    UNKNOWN: '#94a3b8',
  }

  // Calcola angoli per il grafico a torta SVG
  let startAngle = 0
  const slices = states.map(([state, count]) => {
    const sliceAngle = (count / total) * 360
    const endAngle = startAngle + sliceAngle

    // Calcola coordinate per l'arco SVG
    const radStart = (startAngle * Math.PI) / 180
    const radEnd = (endAngle * Math.PI) / 180

    const x1 = 100 + 80 * Math.cos(radStart)
    const y1 = 100 + 80 * Math.sin(radStart)
    const x2 = 100 + 80 * Math.cos(radEnd)
    const y2 = 100 + 80 * Math.sin(radEnd)

    const largeArcFlag = sliceAngle > 180 ? 1 : 0

    const pathData = [
      'M 100 100',
      `L ${x1} ${y1}`,
      `A 80 80 0 ${largeArcFlag} 1 ${x2} ${y2}`,
      'Z',
    ].join(' ')

    startAngle = endAngle

    return {
      state,
      count,
      percent: ((count / total) * 100).toFixed(0),
      color: colors[state] || '#94a3b8',
      pathData,
    }
  })

  // Ruota di -90 gradi per partire dall'alto
  // (SVG parte da destra, noi vogliamo partire dall'alto)

  return (
    <div className="pie-chart-container">
      <h3 className="pie-chart-title">Stato Server</h3>
      <div className="pie-chart-wrapper">
        <svg className="pie-chart" viewBox="0 0 200 200">
          {slices.map((slice, i) => (
            <path
              key={i}
              d={slice.pathData}
              fill={slice.color}
              className="pie-slice"
            />
          ))}
          <circle cx="100" cy="100" r="40" fill="#ffffff" className="pie-center" />
          <text
            x="100"
            y="105"
            textAnchor="middle"
            fontSize="14"
            fontWeight="bold"
            fill="#1a1a1a"
          >
            {total}
          </text>
          <text
            x="100"
            y="122"
            textAnchor="middle"
            fontSize="11"
            fill="#6b7280"
          >
            server
          </text>
        </svg>

        <div className="pie-legend">
          {slices.map((slice, i) => (
            <div key={i} className="legend-item">
              <span
                className="legend-color"
                style={{ backgroundColor: slice.color }}
              />
              <span className="legend-label">{slice.state}</span>
              <span className="legend-value">{slice.count} ({slice.percent}%)</span>
            </div>
          ))}
        </div>
      </div>
    </div>
  )
}
