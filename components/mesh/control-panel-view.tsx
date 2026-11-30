const networkFacts = [
  { label: 'Peer identity', value: 'Stable local Ed25519 key', detail: 'The CLI identity is converted to a native libp2p PeerId.' },
  { label: 'LAN discovery', value: 'mDNS behavior added', detail: 'Peers discovered on the local network are added to the Kademlia routing table.' },
  { label: 'Secure transports', value: 'QUIC + TCP / Noise', detail: 'QUIC uses its authenticated TLS transport; TCP connections use Noise.' },
  { label: 'DHT', value: 'Kademlia behavior added', detail: 'The in-memory routing store is process-local; no public bootstrap service is configured.' },
]

function PanelHeader({ eyebrow, title, description, titleId }: { eyebrow: string; title: string; description: string; titleId: string }) {
  return (
    <header className="panel-heading">
      <div className="section-kicker">{eyebrow}</div>
      <h1 id={titleId}>{title}</h1>
      <p>{description}</p>
    </header>
  )
}

function NetworkPanel() {
  return (
    <section className="control-panel-view" id="network" aria-labelledby="network-title">
      <PanelHeader eyebrow="PEER FABRIC / 01" title="Network" titleId="network-title" description="The first networking layer is wired into the CLI. It is not running in this browser preview, and its Rust build has not yet been verified." />
      <div className="panel-alert" role="status"><span className="panel-alert-dot" /><div><strong>No live node connection</strong><p>Run the Rust CLI&apos;s <code>mesh network</code> command on a host to start discovery. This web preview has no daemon API and cannot see peers.</p></div><span className="panel-state">SOURCE ONLY</span></div>
      <div className="panel-fact-grid">{networkFacts.map((fact, index) => <article className="panel-card" key={fact.label}><span className="panel-card-index">0{index + 1}</span><span className="panel-card-label">{fact.label}</span><strong>{fact.value}</strong><p>{fact.detail}</p></article>)}</div>
      <section className="panel-log" aria-labelledby="network-events-title"><div className="panel-log-heading"><div><div className="section-kicker">OBSERVABILITY</div><h2 id="network-events-title">Peer events</h2></div><span className="panel-state muted">AWAITING DAEMON IPC</span></div><div className="panel-log-empty"><span className="empty-mark" aria-hidden="true">—</span><p>No network events are available to this page.</p></div></section>
    </section>
  )
}

function TasksPanel() {
  return (
    <section className="control-panel-view" id="tasks" aria-labelledby="tasks-title">
      <PanelHeader eyebrow="WORKLOAD CONTROL / 02" title="Tasks" titleId="tasks-title" description="Inspect durable local task records and the planned distributed lifecycle without inventing live jobs." />
      <div className="panel-alert" role="status"><span className="panel-alert-dot" /><div><strong>Browser is not connected to a MESH node</strong><p>The Rust node stores task records in SQLite, but there is no daemon IPC or task submission API yet. No task data is being shown here.</p></div><span className="panel-state">UNAVAILABLE</span></div>
      <div className="panel-log"><div className="panel-log-heading"><div><div className="section-kicker">LOCAL QUEUE</div><h2>Task records</h2></div><span className="panel-state muted">NO API CONNECTION</span></div><div className="panel-log-empty"><span className="empty-mark" aria-hidden="true">—</span><p>Connect a future local daemon API to inspect or manage tasks.</p></div></div>
      <div className="panel-note"><strong>Implemented locally</strong><p>Typed lifecycle validation and SQLite persistence exist in the Rust workspace. Remote scheduling, workload execution, cancel, and output retrieval are not implemented.</p></div>
    </section>
  )
}

function ResourcesPanel() {
  return (
    <section className="control-panel-view" id="resources" aria-labelledby="resources-title">
      <PanelHeader eyebrow="NODE CAPACITY / 03" title="Resources" titleId="resources-title" description="Resource contribution stays opt-in. This preview never estimates or simulates machine capacity." />
      <div className="panel-alert" role="status"><span className="panel-alert-dot" /><div><strong>No host metrics available in the browser</strong><p>The Rust CLI can sample local CPU and memory when run on a node. This hosted page cannot inspect your device.</p></div><span className="panel-state">NOT CONNECTED</span></div>
      <div className="panel-fact-grid resource-facts"><article className="panel-card"><span className="panel-card-label">CPU</span><strong>—</strong><p>Live sampling is available only from the local CLI.</p></article><article className="panel-card"><span className="panel-card-label">Memory</span><strong>—</strong><p>No device telemetry is read or transmitted by this page.</p></article><article className="panel-card"><span className="panel-card-label">Contribution</span><strong>Disabled</strong><p>Resource limits and remote execution are not implemented.</p></article></div>
    </section>
  )
}

function SettingsPanel() {
  return (
    <section className="control-panel-view" id="settings" aria-labelledby="settings-title">
      <PanelHeader eyebrow="LOCAL NODE / 04" title="Settings" titleId="settings-title" description="Current node configuration comes from the CLI. Sensitive identity material remains on the host." />
      <div className="panel-settings-list"><div className="panel-setting"><div><strong>Node identity</strong><p>Persisted Ed25519 key; secret bytes are not displayed by the CLI.</p></div><span className="panel-state">LOCAL ONLY</span></div><div className="panel-setting"><div><strong>Data directory</strong><p>CLI <code>--data-dir</code>, <code>MESH_DATA_DIR</code>, or <code>~/.mesh</code> by default.</p></div><span className="panel-state muted">CLI CONFIGURED</span></div><div className="panel-setting"><div><strong>Remote execution</strong><p>Not available. No remote workload is accepted or executed.</p></div><span className="panel-state muted">DISABLED</span></div><div className="panel-setting"><div><strong>Desktop API</strong><p>Not implemented; settings cannot be edited from this preview.</p></div><span className="panel-state muted">PLANNED</span></div></div>
    </section>
  )
}

export function ControlPanelView({ active }: { active: string }) {
  if (active === 'Network') return <NetworkPanel />
  if (active === 'Tasks') return <TasksPanel />
  if (active === 'Resources') return <ResourcesPanel />
  if (active === 'Settings') return <SettingsPanel />
  return null
}
