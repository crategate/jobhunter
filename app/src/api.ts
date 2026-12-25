// WO2 API client. Endpoints (see DECISIONS 2026-12-25 WO2 entry):
//   GET  /now            -> { lead: Lead | null }
//   GET  /next           -> { lead: Lead | null }
//   POST /leads/:id/done -> Lead
//   POST /leads/:id/skip -> Lead (body optional)
// Errors: { error: { code, message } }

export interface Lead {
  id: string
  url: string
  kind: string
  state: string
  payload_json: unknown
  created_at: string
  updated_at: string
}

export interface ApiError {
  code: string
  message: string
}

export const BASE = import.meta.env.VITE_ENGINE_URL ?? 'http://127.0.0.1:8787'

async function request<T>(path: string, init?: RequestInit): Promise<T> {
  const res = await fetch(`${BASE}${path}`, init)
  if (!res.ok) {
    let message = `HTTP ${res.status}`
    try {
      const body = (await res.json()) as { error?: ApiError }
      if (body.error) message = `${body.error.code}: ${body.error.message}`
    } catch {
      // keep the HTTP status as the message
    }
    throw new Error(message)
  }
  return (await res.json()) as T
}

export const api = {
  now: () => request<{ lead: Lead | null }>('/now'),
  next: () => request<{ lead: Lead | null }>('/next'),
  done: (id: string) =>
    request<Lead>(`/leads/${id}/done`, { method: 'POST' }),
  skip: (id: string) =>
    request<Lead>(`/leads/${id}/skip`, { method: 'POST' }),
}
