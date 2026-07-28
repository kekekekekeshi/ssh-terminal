use russh::client;
use russh::keys::key::PublicKey;
use russh::ChannelMsg;
use std::collections::HashMap;
use std::sync::Arc;
use tauri::{AppHandle, Emitter};
use tokio::sync::Mutex;
use tokio::sync::mpsc;
use uuid::Uuid;

struct ClientHandler;

#[async_trait::async_trait]
impl client::Handler for ClientHandler {
    type Error = russh::Error;

    async fn check_server_key(
        &mut self,
        _server_public_key: &PublicKey,
    ) -> Result<bool, Self::Error> {
        // 接受所有服务器密钥（与原 Electron 版行为一致）
        Ok(true)
    }
}

enum SshCommand {
    Data(Vec<u8>),
    Resize(u32, u32),
    Disconnect,
}

struct SshSession {
    #[allow(dead_code)]
    handle: client::Handle<ClientHandler>,
    cmd_tx: mpsc::Sender<SshCommand>,
}

#[derive(Clone)]
pub struct SshService {
    sessions: Arc<Mutex<HashMap<String, SshSession>>>,
}

impl SshService {
    pub fn new() -> Self {
        Self {
            sessions: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    pub async fn connect(
        &self,
        app: AppHandle,
        host: String,
        port: u16,
        username: String,
        password: String,
        timeout_secs: u64,
    ) -> Result<String, String> {
        let session_id = Uuid::new_v4().to_string();
        let config = client::Config {
            inactivity_timeout: Some(std::time::Duration::from_secs(timeout_secs)),
            ..Default::default()
        };

        let mut handle = client::connect(
            Arc::new(config),
            (host.as_str(), port),
            ClientHandler,
        )
        .await
        .map_err(|e| format!("SSH连接失败: {}", e))?;

        let auth_ok = handle
            .authenticate_password(username, password)
            .await
            .map_err(|e| format!("认证失败: {}", e))?;

        if !auth_ok {
            return Err("用户名或密码错误".into());
        }

        let mut channel = handle
            .channel_open_session()
            .await
            .map_err(|e| format!("打开通道失败: {}", e))?;

        channel
            .request_pty(
                false,
                "xterm-256color",
                80,
                24,
                0,
                0,
                &[],
            )
            .await
            .map_err(|e| format!("请求PTY失败: {}", e))?;

        channel
            .request_shell(false)
            .await
            .map_err(|e| format!("请求Shell失败: {}", e))?;

        let (cmd_tx, mut cmd_rx) = mpsc::channel::<SshCommand>(32);
        let sid = session_id.clone();
        let sessions = self.sessions.clone();
        let app_clone = app.clone();

        // 启动任务来读取通道数据并处理命令
        tokio::spawn(async move {
            loop {
                tokio::select! {
                    msg = channel.wait() => {
                        match msg {
                            Some(ChannelMsg::Data { ref data }) => {
                                let text = String::from_utf8_lossy(&data[..]).to_string();
                                let _ = app_clone.emit("ssh:data", serde_json::json!({
                                    "sessionId": sid,
                                    "data": text
                                }));
                            }
                            Some(ChannelMsg::ExtendedData { ref data, .. }) => {
                                let text = String::from_utf8_lossy(&data[..]).to_string();
                                let _ = app_clone.emit("ssh:error", serde_json::json!({
                                    "sessionId": sid,
                                    "data": text
                                }));
                            }
                            Some(ChannelMsg::Eof) | Some(ChannelMsg::Close) | None => {
                                let _ = app_clone.emit("ssh:close", serde_json::json!({
                                    "sessionId": sid
                                }));
                                let mut sessions_lock = sessions.lock().await;
                                sessions_lock.remove(&sid);
                                break;
                            }
                            _ => {}
                        }
                    }
                    cmd = cmd_rx.recv() => {
                        match cmd {
                            Some(SshCommand::Data(data)) => {
                                if channel.data(&data[..]).await.is_err() {
                                    break;
                                }
                            }
                            Some(SshCommand::Resize(cols, rows)) => {
                                let _ = channel.window_change(cols, rows, 0, 0).await;
                            }
                            Some(SshCommand::Disconnect) | None => {
                                let _ = channel.close().await;
                                break;
                            }
                        }
                    }
                }
            }
        });

        self.sessions.lock().await.insert(
            session_id.clone(),
            SshSession { handle, cmd_tx },
        );

        Ok(session_id)
    }

    pub async fn disconnect(&self, session_id: &str) -> Result<bool, String> {
        let mut sessions = self.sessions.lock().await;
        if let Some(session) = sessions.remove(session_id) {
            let _ = session.cmd_tx.send(SshCommand::Disconnect).await;
        }
        Ok(true)
    }

    pub async fn send_data(&self, session_id: &str, data: &str) -> Result<bool, String> {
        let sessions = self.sessions.lock().await;
        if let Some(session) = sessions.get(session_id) {
            session
                .cmd_tx
                .send(SshCommand::Data(data.as_bytes().to_vec()))
                .await
                .map_err(|e| e.to_string())?;
            Ok(true)
        } else {
            Ok(false)
        }
    }

    pub async fn resize(&self, session_id: &str, cols: u32, rows: u32) -> Result<bool, String> {
        let sessions = self.sessions.lock().await;
        if let Some(session) = sessions.get(session_id) {
            session
                .cmd_tx
                .send(SshCommand::Resize(cols, rows))
                .await
                .map_err(|e| e.to_string())?;
            Ok(true)
        } else {
            Ok(false)
        }
    }

    pub async fn close_all(&self) {
        let mut sessions = self.sessions.lock().await;
        let removed: Vec<_> = sessions.drain().collect();
        drop(sessions);
        for (_, session) in removed {
            let _ = session.cmd_tx.send(SshCommand::Disconnect).await;
        }
    }
}
