import { useEffect } from 'react'
import { startEvents, useCockpit } from './store'
import type { Lead } from './api'
import './App.css'

function payloadSummary(payload: unknown): string | null {
  if (payload == null || typeof payload !== 'object') return null
  const entries = Object.entries(payload as Record<string, unknown>)
  if (entries.length === 0) return null
  return entries
    .slice(0, 4)
    .map(([k, v]) => `${k}: ${typeof v === 'object' ? JSON.stringify(v) : String(v)}`)
    .join(' · ')
}

function LeadCard({ lead }: { lead: Lead }) {
  return (
    <div className="lead-card">
      <div className="lead-kind">{lead.kind}</div>
      <a className="lead-url" href={lead.url} target="_blank" rel="noreferrer">
        {lead.url}
      </a>
      {payloadSummary(lead.payload_json) && (
        <div className="lead-payload">{payloadSummary(lead.payload_json)}</div>
      )}
    </div>
  )
}

function App() {
  const { current, next, connection, busy, lastError, refresh, done, skip } =
    useCockpit()

  useEffect(() => {
    void refresh()
    return startEvents()
  }, [refresh])

  return (
    <div className="cockpit">
      <header className="statusbar">
        <span className={connection === 'connected' ? 'dot on' : 'dot off'} />
        <span>{connection === 'connected' ? 'engine up' : 'engine down'}</span>
        {lastError && <span className="error">last action failed: {lastError}</span>}
      </header>

      <main className="columns">
        <section className="now-column">
          {current ? (
            <>
              <h2>Now</h2>
              <LeadCard lead={current} />
              <div className="actions">
                <button type="button" onClick={() => void done()} disabled={busy}>
                  Done
                </button>
                <button type="button" className="secondary" onClick={() => void skip()} disabled={busy}>
                  Skip
                </button>
              </div>
            </>
          ) : (
            <div className="empty">
              <h2>Nothing in Now</h2>
              <p>{connection === 'connected' ? 'waiting for the next lead…' : 'engine unreachable'}</p>
            </div>
          )}
        </section>

        <aside className="stage-panel">
          <span className="stage-label">Brave window — reserved</span>
        </aside>
      </main>

      <footer className="next-strip">
        {next ? (
          <>
            <span className="next-label">Up next</span>
            <LeadCard lead={next} />
          </>
        ) : (
          <span className="next-label">Up next: nothing ready</span>
        )}
      </footer>
    </div>
  )
}

export default App
