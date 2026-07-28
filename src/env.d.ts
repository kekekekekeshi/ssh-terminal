/// <reference types="vite/client" />

declare module '*.vue' {
  import type { DefineComponent } from 'vue'
  const component: DefineComponent<{}, {}, any>
  export default component
}

interface AppSettings {
  theme: string
  fontFamily: string
  fontSize: number
  connectionTimeout: number
}

interface Group {
  id: number
  name: string
  description?: string
  created_at?: string
}

interface Connection {
  id: number
  name: string
  host: string
  port: number
  username: string
  password: string
  timeout: number
  group_id: number | null
  group_name?: string
  created_at?: string
}

interface TabSession {
  id: string
  connectionId: number
  title: string
  status: 'connecting' | 'connected' | 'disconnected' | 'error'
  sessionId?: string
}
