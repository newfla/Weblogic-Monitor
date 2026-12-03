export default function Sidebar({ user, host, onLogout }) {
  return (
    <aside className="sidebar">
      <div className="brand">WebLogic Monitor</div>
      <nav>
        <ul>
          <li>
            <a href="#" className="nav-link active">
              Stato Server
            </a>
          </li>
        </ul>
      </nav>
      <div className="user-info">
        Connesso come <strong>{user}</strong> su <strong>{host}</strong>
      </div>
      <button className="logout-btn" onClick={onLogout}>
        Esci
      </button>
    </aside>
  )
}
