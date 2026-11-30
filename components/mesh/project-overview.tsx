'use client'

import { useEffect, useState } from 'react'
import { ControlPanelView } from '@/components/mesh/control-panel-view'

const navItems = ['Overview', 'Network', 'Tasks', 'Resources', 'Architecture', 'Roadmap', 'Settings']

const milestones = [
  { number: '01', name: 'Local foundation', detail: 'Identity · resources · durable state', state: 'verification' },
  { number: '02', name: 'Peer networking', detail: 'mDNS · Kademlia · QUIC and Noise transports', state: 'verification' },
  { number: '03', name: 'Safe execution', detail: 'Local WASI runner · cross-host transfer pending', state: 'verification' },
  { number: '04', name: 'Scheduling & recovery', detail: 'Eligibility · fenced leases · bounded retries', state: 'active' },
  { number: '05', name: 'Desktop & developer API', detail: 'Daemon IPC · Tauri · workload tooling', state: 'queued' },
  { number: '06', name: 'Production hardening', detail: 'Security review · cross-platform tests', state: 'queued' },
]

const components = [
  { name: 'Identity', crate: 'mesh-identity', copy: 'Ed25519 node keys, persisted locally with owner-only permissions.', state: 'implemented' },
  { name: 'Resource monitor', crate: 'mesh-monitor', copy: 'Samples local CPU and memory. Contribution limits are not active yet.', state: 'implemented' },
  { name: 'Task lifecycle', crate: 'mesh-core', copy: 'Typed task states with checked transitions and retry accounting.', state: 'implemented' },
  { name: 'Local state', crate: 'mesh-node', copy: 'SQLite task records survive process restarts.', state: 'implemented' },
  { name: 'Peer transport', crate: 'mesh-network', copy: 'mDNS discovery, Kademlia routing, identify, QUIC and TCP/Noise source added; multi-host behavior remains unverified.', state: 'in-progress' },
  { name: 'WASM runtime', crate: 'mesh-runtime', copy: 'Local Wasmtime/WASI runner verifies signed manifests and module hashes with bounded guest resources and output.', state: 'implemented' },
  { name: 'Scheduler', crate: 'mesh-scheduler', copy: 'Deterministic eligibility, durable assignment leases, fencing tokens, deadlines, and retry budgets.', state: 'in-progress' },
]

function Mark({ className = '' }: { className?: string }) {
  return <span aria-hidden="true" className={`mesh-mark ${className}`}><i /><i /><i /><i /></span>
}

export function ProjectOverview() {
  const [active, setActive] = useState('Overview')
  const isPanel = ['Network', 'Tasks', 'Resources', 'Settings'].includes(active)

  useEffect(() => {
    const syncActivePanel = () => {
      const hash = window.location.hash.slice(1).toLowerCase()
      const matchingItem = navItems.find((item) => item.toLowerCase() === hash)
      if (matchingItem) setActive(matchingItem)
    }
    syncActivePanel()
    window.addEventListener('hashchange', syncActivePanel)
    return () => window.removeEventListener('hashchange', syncActivePanel)
  }, [])

  return (
    <main className="mesh-shell">
      <aside className="mesh-sidebar">
        <a className="mesh-brand" href="#overview" onClick={() => setActive('Overview')}>
          <Mark /><span>MESH</span><span className="brand-tag">NODE SYSTEMS</span>
        </a>
        <div className="sidebar-section-label">PROJECT</div>
        <nav aria-label="Project navigation" className="mesh-nav">
          {navItems.map((item, index) => <a key={item} href={`#${item.toLowerCase()}`} aria-current={active === item ? 'location' : undefined} className={active === item ? 'selected' : ''} onClick={() => setActive(item)}><span className="nav-index">0{index + 1}</span>{item}</a>)}
        </nav>
        <div className="sidebar-bottom">
          <div className="phase-indicator"><span className="phase-dot" /><div><strong>PHASE 04 / 06</strong><small>Scheduling · first cut</small></div></div>
          <p>Decentralised by design.<br />Honest about what exists.</p>
          <span className="version-tag">ENGINEERING PREVIEW · 0.1.0</span>
        </div>
      </aside>

      <div className="mesh-main">
        <header className="mesh-topbar">
          <div className="breadcrumb">MESH <span>/</span> <strong>{active}</strong></div>
          <div className="preview-badge"><span /> MESH CONTROL SURFACE <span className="badge-divider">/</span> DAEMON NOT CONNECTED</div>
        </header>

        <div className="mesh-overview" hidden={isPanel}>
        <section className="hero" id="overview">
          <div className="eyebrow"><span className="eyebrow-line" /> OPEN COMPUTE FABRIC <span className="eyebrow-version">ENGINEERING NOTE 001</span></div>
          <div className="hero-layout">
            <div className="hero-copy">
              <h1>Compute, without<br /><em>the centre.</em></h1>
              <p className="hero-description">An open network where independent machines contribute spare capacity, execute isolated workloads, and verify one another — without a coordination server.</p>
              <div className="hero-actions"><a href="#architecture" className="primary-link">Explore the architecture <span aria-hidden="true">↗</span></a><a href="#roadmap" className="text-link">View build sequence <span aria-hidden="true">↓</span></a></div>
            </div>
            <div className="network-sketch" aria-label="Conceptual illustration of independent peers connecting directly">
              <div className="sketch-label">TARGET TOPOLOGY <span>NO COORDINATOR</span></div>
              <svg viewBox="0 0 360 240" role="img" aria-labelledby="meshDiagramTitle" className="network-svg">
                <title id="meshDiagramTitle">Conceptual peer-to-peer network topology</title>
                <g className="connections"><path d="M180 54 84 104M180 54l96 50M84 104l38 91M276 104l-38 91M84 104l192 0M122 195l116 0M180 54l58 141" /></g>
                <g className="node node-central"><circle cx="180" cy="54" r="14" /><circle cx="180" cy="54" r="4" /></g>
                <g className="node"><circle cx="84" cy="104" r="11" /><circle cx="84" cy="104" r="3" /></g>
                <g className="node"><circle cx="276" cy="104" r="11" /><circle cx="276" cy="104" r="3" /></g>
                <g className="node"><circle cx="122" cy="195" r="11" /><circle cx="122" cy="195" r="3" /></g>
                <g className="node"><circle cx="238" cy="195" r="11" /><circle cx="238" cy="195" r="3" /></g>
                <text x="180" y="25" textAnchor="middle">PEER A</text><text x="47" y="101">PEER B</text><text x="291" y="101">PEER C</text><text x="122" y="224" textAnchor="middle">PEER D</text><text x="238" y="224" textAnchor="middle">PEER E</text>
              </svg>
              <p className="sketch-footnote"><span>— —</span> illustrative topology · live peer telemetry unavailable</p>
            </div>
          </div>
          <div className="hero-rule"><span>01 / FOUNDATIONS</span><span>STATUS: IN DEVELOPMENT</span><span>LAST UPDATED · 2026.11</span></div>
        </section>

        <section className="truth-banner" aria-label="Implementation status notice">
          <div className="truth-icon">i</div>
          <div><strong>Local execution and scheduler foundations added — not a live distributed node.</strong><p>A bounded Wasmtime/WASI runner verifies signed manifests and module hashes. The scheduler now has deterministic peer eligibility, durable assignment leases, fencing tokens, and bounded retries. Multi-host behavior, cross-host workload transfer, daemon IPC, and Rust verification of this scheduler change remain incomplete.</p></div>
          <span className="truth-status">PHASE 04 · IN DEVELOPMENT</span>
        </section>

        <section className="section-block" id="architecture">
          <div className="section-heading"><div><div className="section-kicker">SYSTEM MAP <span>02</span></div><h2>Built in boundaries.</h2></div><p>Small subsystems with explicit contracts. Each milestone adds a verified capability — never a simulated status screen.</p></div>
          <div className="component-grid">{components.map((component, index) => <article className="component-card" key={component.name}><div className="component-top"><span className="component-number">0{index + 1}</span><span className={`state-pill ${component.state}`}>{component.state === 'implemented' ? 'IN WORKSPACE' : component.state === 'in-progress' ? 'IN DEVELOPMENT' : 'PLANNED'}</span></div><h3>{component.name}</h3><code>{component.crate}</code><p>{component.copy}</p></article>)}</div>
        </section>

        <section className="section-block roadmap-section" id="roadmap">
          <div className="section-heading"><div><div className="section-kicker">DELIVERY SEQUENCE <span>03</span></div><h2>Proof before polish.</h2></div><p>Acceptance is measured across real nodes. The first network milestone is two computers finding and authenticating one another on a LAN.</p></div>
          <div className="roadmap-list">{milestones.map((milestone) => <article key={milestone.number} className={`roadmap-row ${milestone.state}`}><span className="roadmap-number">{milestone.number}</span><div className="roadmap-content"><h3>{milestone.name}</h3><p>{milestone.detail}</p></div><span className="roadmap-state">{milestone.state === 'active' ? 'IN DEVELOPMENT' : milestone.state === 'verification' ? 'VERIFY / INCOMPLETE' : 'NOT STARTED'}</span><span className="roadmap-chevron" aria-hidden="true">↗</span></article>)}</div>
        </section>

        <footer className="mesh-footer"><a href="#overview" className="footer-brand"><Mark /> MESH</a><span>Open engineering project · Peer discovery in development</span><a href="https://github.com/FernLeDev/Mesh" target="_blank" rel="noreferrer">Repository <span aria-hidden="true">↗</span></a></footer>
        </div>
        <ControlPanelView active={active} />
      </div>
    </main>
  )
}
