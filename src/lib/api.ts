import { invoke } from '@tauri-apps/api/core'
import { listen, type UnlistenFn } from '@tauri-apps/api/event'

// ==================== Settings ====================
export async function settingsGet(): Promise<AppSettings> {
  return invoke<AppSettings>('settings_get')
}

export async function settingsSave(settings: AppSettings): Promise<AppSettings> {
  return invoke<AppSettings>('settings_save', { settings })
}

// ==================== Group ====================
export async function groupList(): Promise<Group[]> {
  return invoke<Group[]>('group_list')
}

export async function groupCreate(group: { name: string; description?: string }): Promise<Group> {
  return invoke<Group>('group_create', { group })
}

export async function groupDelete(id: number): Promise<boolean> {
  return invoke<boolean>('group_delete', { id })
}

// ==================== Connection ====================
export async function connectionList(): Promise<Connection[]> {
  return invoke<Connection[]>('connection_list')
}

export async function connectionCreate(conn: Omit<Connection, 'id' | 'created_at'>): Promise<Connection> {
  return invoke<Connection>('connection_create', { conn })
}

export async function connectionDelete(id: number): Promise<boolean> {
  return invoke<boolean>('connection_delete', { id })
}

export async function connectionUpdate(id: number, conn: Partial<Connection>): Promise<boolean> {
  return invoke<boolean>('connection_update', { id, conn })
}

// ==================== SSH ====================
export async function sshConnect(connectionId: number): Promise<string> {
  return invoke<string>('ssh_connect', { connectionId })
}

export async function sshDisconnect(sessionId: string): Promise<boolean> {
  return invoke<boolean>('ssh_disconnect', { sessionId })
}

export async function sshSendData(sessionId: string, data: string): Promise<boolean> {
  return invoke<boolean>('ssh_send_data', { sessionId, data })
}

export async function sshResize(sessionId: string, cols: number, rows: number): Promise<boolean> {
  return invoke<boolean>('ssh_resize', { sessionId, cols, rows })
}

export async function onSshData(callback: (data: { sessionId: string; data: string }) => void): Promise<UnlistenFn> {
  return listen<{ sessionId: string; data: string }>('ssh:data', (event) => {
    callback(event.payload)
  })
}

export async function onSshClose(callback: (data: { sessionId: string }) => void): Promise<UnlistenFn> {
  return listen<{ sessionId: string }>('ssh:close', (event) => {
    callback(event.payload)
  })
}

export async function onSshError(callback: (data: { sessionId: string; data?: string; error?: string }) => void): Promise<UnlistenFn> {
  return listen<{ sessionId: string; data?: string }>('ssh:error', (event) => {
    callback(event.payload)
  })
}
