import { create } from 'zustand'
import { api, BASE, type Lead } from './api'

// D9: the app never stores state of its own — this store mirrors the engine
// API only (current lead, next lead, connection status). The engine pushes a
// {"type":"changed"} notice over WS /events after every mutation; the store
// re-pulls /now + /next on each notice. Data never travels on the wire.

export type Connection = 'connected' | 'disconnected'

interface CockpitState {
  current: Lead | null
  next: Lead | null
  connection: Connection
  busy: boolean
  lastError: string | null
  refresh: () => Promise<void>
  done: () => Promise<void>
  skip: () => Promise<void>
}

export const useCockpit = create<CockpitState>((set, get) => ({
  current: null,
  next: null,
  connection: 'disconnected',
  busy: false,
  lastError: null,

  refresh: async () => {
    try {
      const [now, next] = await Promise.all([api.now(), api.next()])
      set({ current: now.lead, next: next.lead, connection: 'connected', lastError: null })
    } catch (err) {
      set({
        connection: 'disconnected',
        lastError: err instanceof Error ? err.message : String(err),
      })
    }
  },

  done: async () => {
    const lead = get().current
    if (!lead || get().busy) return
    set({ busy: true })
    try {
      await api.done(lead.id)
      await get().refresh()
    } catch (err) {
      set({ lastError: err instanceof Error ? err.message : String(err) })
    } finally {
      set({ busy: false })
    }
  },

  skip: async () => {
    const lead = get().current
    if (!lead || get().busy) return
    set({ busy: true })
    try {
      await api.skip(lead.id)
      await get().refresh()
    } catch (err) {
      set({ lastError: err instanceof Error ? err.message : String(err) })
    } finally {
      set({ busy: false })
    }
  },
}))

// Subscribes to the engine's change notices and re-pulls on each one.
// Reconnects with a small delay after a drop; the statusbar reflects the
// socket state, so a dead engine shows "engine down" within ~a second.
export function startEvents(): () => void {
  let ws: WebSocket | null = null
  let timer: ReturnType<typeof setTimeout> | undefined
  let closed = false

  const connect = () => {
    const base = BASE.replace(/^http/, 'ws')
    ws = new WebSocket(`${base}/events`)
    ws.onopen = () => void useCockpit.getState().refresh()
    ws.onmessage = () => void useCockpit.getState().refresh()
    ws.onclose = () => {
      if (closed) return
      useCockpit.setState({ connection: 'disconnected' })
      timer = setTimeout(connect, 1000)
    }
  }
  connect()

  return () => {
    closed = true
    clearTimeout(timer)
    ws?.close()
  }
}
