import { invoke } from '@tauri-apps/api/core'
import './main.css'

// --- Stato applicazione ---
let currentHost = ''
let currentUser = ''
let currentPassword = ''

// --- Elementi DOM ---
const loginView = document.getElementById('login-view')
const mainView = document.getElementById('main-view')
const loginForm = document.getElementById('login-form')
const loginError = document.getElementById('login-error')
const loginBtn = document.getElementById('login-btn')
const logoutBtn = document.getElementById('logout-btn')
const refreshBtn = document.getElementById('refresh-btn')
const sidebarUser = document.getElementById('sidebar-user')
const serversLoading = document.getElementById('servers-loading')
const serversError = document.getElementById('servers-error')
const serversTableBody = document.querySelector('#servers-table tbody')
const hostInput = document.getElementById('host')
const userInput = document.getElementById('user')
const passwordInput = document.getElementById('password')

// --- Navigazione view ---
function showView(viewName) {
  document.querySelectorAll('.nav-link').forEach((l) => l.classList.remove('active'))
  document.querySelectorAll('.view').forEach((v) => v.classList.remove('active'))
  const link = document.querySelector(`[data-view="${viewName}"]`)
  if (link) link.classList.add('active')
  const section = document.getElementById(`${viewName}-view`)
  if (section) section.classList.add('active')
  document.getElementById('page-title').textContent = link ? link.textContent.trim() : ''
}

// --- Login ---
loginForm.addEventListener('submit', async (e) => {
  e.preventDefault()
  loginError.textContent = ''
  loginBtn.disabled = true
  loginBtn.textContent = 'Connessione in corso...'

  const host = hostInput.value.trim()
  const user = userInput.value.trim()
  const password = passwordInput.value

  const fullHost = host

  try {
    const result = await invoke('login', {
      host: fullHost,
      user,
      password,
    })

    if (result === 'ok') {
      currentHost = fullHost
      currentUser = user
      currentPassword = password
      sidebarUser.textContent = `Connesso come ${user} su ${fullHost}`
      loginView.classList.add('hidden')
      mainView.classList.remove('hidden')
      await loadServers()
    } else {
      alert('Login fallito: ' + result)
    }
  } catch (err) {
    console.error('[DEBUG] login error:', err)
    alert('Errore di connessione: ' + String(err))
  } finally {
    loginBtn.disabled = false
    loginBtn.textContent = 'Connetti'
  }
})

// --- Logout ---
logoutBtn.addEventListener('click', () => {
  currentHost = ''
  currentUser = ''
  currentPassword = ''
  mainView.classList.add('hidden')
  loginView.classList.remove('hidden')
  loginForm.reset()
  loginError.textContent = ''
})

// --- Caricamento server ---
async function loadServers() {
  serversLoading.classList.remove('hidden')
  serversError.textContent = ''
  serversTableBody.innerHTML = ''

  try {
    const servers = await invoke('get_servers', {
      host: currentHost,
      user: currentUser,
      password: currentPassword,
    })

    serversLoading.classList.add('hidden')
    renderServers(servers)
  } catch (err) {
    serversLoading.classList.add('hidden')
    serversError.textContent = String(err)
  }
}

let sortField = 'name'
let sortAsc = true
let currentServers = []

function sortTable(field) {
  if (sortField === field) {
    sortAsc = !sortAsc
  } else {
    sortField = field
    sortAsc = true
  }
  renderServers(currentServers)
}

window.sortTable = sortTable

function renderServers(servers) {
  currentServers = servers
  serversTableBody.innerHTML = ''
  const now = new Date().toLocaleString('it-IT')

  const sorted = [...servers].sort((a, b) => {
    const va = sortField === 'name' ? a.name : a.state
    const vb = sortField === 'name' ? b.name : b.state
    if (va < vb) return sortAsc ? -1 : 1
    if (va > vb) return sortAsc ? 1 : -1
    return 0
  })

  for (const s of sorted) {
    const row = document.createElement('tr')

    const stateBadge = document.createElement('span')
    stateBadge.className = `badge badge-${s.state.toLowerCase()}`
    stateBadge.textContent = s.state

    row.innerHTML = `
      <td>${escapeHtml(s.name)}</td>
      <td></td>
      <td>${now}</td>
    `
    row.querySelector('td:nth-child(2)').appendChild(stateBadge)
    serversTableBody.appendChild(row)
  }
}

function escapeHtml(text) {
  const div = document.createElement('div')
  div.textContent = text
  return div.innerHTML
}

refreshBtn.addEventListener('click', loadServers)
