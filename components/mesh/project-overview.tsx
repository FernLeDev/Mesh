'use client'

import { useState } from 'react'

const milestones = [
  { number: '01', name: 'Local foundation', detail: 'Identity · resources · durable state', state: 'active' },
  { number: '02', name: 'Peer networking', detail: 'mDNS · Kademlia · authenticated transport', state: 'queued' },
  { number: '03', name: 'Safe execution', detail: 'WASM · content-addressed transfer', state: 'queued' },
  { number: '04', name: 'Scheduling & recovery', detail: 'Placement · retries · idempotency', state: 'queued' },
  { number: '05', name: 'Desktop & developer API', detail: 'Daemon IPC · Tauri · workload tooling', state: 'queued' },
  { number: '06', name: 'Production hardening', detail: 'Security review · cross-platform tests', state: 'queued' },
]

const components = [
  { name: 'Identity', crate: 'mesh-identity', copy: 'Ed25519 node keys, persisted locally with owner-only permissions.', state: 'implemented' },
  { name: 'Resource monitor', crate: 'mesh-monitor', copy: 'Samples local CPU and memory. Contribution limits are not active yet.', state: 'implemented' },
  { name: 'Task lifecycle', crate: 'mesh-core', copy: 'Typed task states with checked transitions and retry accounting.', state: 'implemented' },
  { name: 'Local state', crate: 'mesh-node', copy: 'SQLite task records survive process restarts.', state: 'implemented' },
  { name: 'Peer transport', crate: 'mesh-network · planned', copy: 'No peer connections, discovery, or remote scheduling yet.', state: 'planned' },
  { name: 'WASM runtime', crate: 'mesh-runtime · planned', copy: 'No remote or local workload execution is enabled yet.', state: 'planned' },
]

function Mark({ className = '' }: { className?: string }) {
  return <span aria-hidden="true" className={`mesh-mark ${className}`}><i /><i /><i /><i /></span>
}

export function ProjectOverview() {
  const [active, setActive] = useState('Overview')
  const nav = ['Overview', 'Architecture', 'Roadmap']

  return (
    <main className="mesh-shell">
      <aside className="mesh-sidebar">
        <a className="mesh-brand" href="#overview" onClick={() => setActive('Overview')}>
          <Mark /><span>MESH</span><span className="brand-tag">NODE SYSTEMS</span>
        </a>
        <div className="sidebar-section-label">PROJECT</div>
        <nav aria-label="Project navigation" className="mesh-nav">
          {nav.map((item, index) => <a key={item} href={`#${item.toLowerCase()}`} className={active === item ? 'selected' : ''} onClick={() => setActive(item)}><span className="nav-index">0{index + 1}</span>{item}</a>)}
        </nav>
        <div className="sidebar-bottom">
          <div className="phase-indicator"><span className="phase-dot" /><div><strong>PHASE 01 / 06</strong><small>Local foundation</small></div></div>
          <p>Decentralised by design.<br />Honest about what exists.</p>
          <span className="version-tag">ENGINEERING PREVIEW · 0.1.0</span>
        </div>
      </aside>

      <div className="mesh-main">
        <header className="mesh-topbar">
          <div className="breadcrumb">MESH <span>/</span> <strong>{active}</strong></div>
          <div className="preview-badge"><span /> PROJECT OVERVIEW <span className="badge-divider">/</span> NOT A LIVE NODE</div>
        </header>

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
              <p className="sketch-footnote"><span>— —</span> illustrative topology · networking is not implemented yet</p>
            </div>
          </div>
          <div className="hero-rule"><span>01 / FOUNDATIONS</span><span>STATUS: IN DEVELOPMENT</span><span>LAST UPDATED · 2026.11</span></div>
        </section>

        <section className="truth-banner" aria-label="Implementation status notice">
          <div className="truth-icon">i</div>
          <div><strong>Early foundation — not a functioning distributed network.</strong><p>The current Rust workspace provides local identity, resource sampling, task-state validation, and SQLite persistence. It has no peer transport, daemon service, or workload execution yet.</p></div>
          <span className="truth-status">PHASE 01</span>
        </section>

        <section className="section-block" id="architecture">
          <div className="section-heading"><div><div className="section-kicker">SYSTEM MAP <span>02</span></div><h2>Built in boundaries.</h2></div><p>Small subsystems with explicit contracts. Each milestone adds a verified capability — never a simulated status screen.</p></div>
          <div className="component-grid">{components.map((component, index) => <article className="component-card" key={component.name}><div className="component-top"><span className="component-number">0{index + 1}</span><span className={`state-pill ${component.state}`}>{component.state === 'implemented' ? 'IN WORKSPACE' : 'PLANNED'}</span></div><h3>{component.name}</h3><code>{component.crate}</code><p>{component.copy}</p></article>)}</div>
        </section>

        <section className="section-block roadmap-section" id="roadmap">
          <div className="section-heading"><div><div className="section-kicker">DELIVERY SEQUENCE <span>03</span></div><h2>Proof before polish.</h2></div><p>Acceptance is measured across real nodes. The first network milestone is two computers finding and authenticating one another on a LAN.</p></div>
          <div className="roadmap-list">{milestones.map((milestone) => <article key={milestone.number} className={`roadmap-row ${milestone.state}`}><span className="roadmap-number">{milestone.number}</span><div className="roadmap-content"><h3>{milestone.name}</h3><p>{milestone.detail}</p></div><span className="roadmap-state">{milestone.state === 'active' ? 'IN PROGRESS' : 'NOT STARTED'}</span><span className="roadmap-chevron" aria-hidden="true">↗</span></article>)}</div>
        </section>

        <footer className="mesh-footer"><a href="#overview" className="footer-brand"><Mark /> MESH</a><span>Open engineering project · Local-first foundation</span><a href="https://github.com" target="_blank" rel="noreferrer">Repository <span aria-hidden="true">↗</span></a></footer>
      </div>
    </main>
  )
}
