//! The Competitive Companion listener: `POST /` on 127.0.0.1.

use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use axum::Router;
use axum::body::Bytes;
use axum::extract::State;
use axum::http::StatusCode;
use axum::routing::post;
use serde::Serialize;
use tokio::net::TcpListener;
use tokio::task::JoinHandle;

use super::companion::Task;
use super::folder::{Folder, receive};
use crate::{Error, Pool};

/// Where the listener is. `PortInUse` leaves the app running.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(tag = "state", rename_all = "camelCase")]
pub enum ListenerStatus {
    Listening { port: u16 },
    PortInUse { port: u16 },
    Stopped,
}

/// What came of one received body. The shell turns these into events and logs.
#[derive(Debug, Clone)]
pub enum Received {
    /// A folder was created or reused. `open_editor` is false for a batch.
    Folder {
        folder: Box<Folder>,
        open_editor: bool,
    },
    /// The page is not one Kintsugi supports; the text names the URL.
    Rejected(String),
    /// The folder could not be made (disk or database).
    Failed(String),
    /// The body was not valid extension JSON; the extension got a 400.
    Invalid(String),
}

pub type OnReceived = Arc<dyn Fn(Received) + Send + Sync>;

struct Shared {
    pool: Pool,
    default_root: PathBuf,
    on_received: OnReceived,
}

pub struct Listener {
    shared: Arc<Shared>,
    status: Mutex<ListenerStatus>,
    task: tokio::sync::Mutex<Option<JoinHandle<()>>>,
}

impl Listener {
    pub fn new(pool: Pool, default_root: PathBuf, on_received: OnReceived) -> Self {
        Self {
            shared: Arc::new(Shared {
                pool,
                default_root,
                on_received,
            }),
            status: Mutex::new(ListenerStatus::Stopped),
            task: tokio::sync::Mutex::new(None),
        }
    }

    pub fn status(&self) -> ListenerStatus {
        self.status.lock().map_or(ListenerStatus::Stopped, |s| *s)
    }

    fn set_status(&self, status: ListenerStatus) {
        if let Ok(mut current) = self.status.lock() {
            *current = status;
        }
    }

    /// Stops any running listener, then binds `127.0.0.1:<port>` (0 picks a free
    /// port). A busy port is not an error: the status becomes `PortInUse`.
    pub async fn start(&self, port: u16) {
        let mut task = self.task.lock().await;
        if let Some(running) = task.take() {
            running.abort();
            let _ = running.await;
        }
        let socket = match TcpListener::bind(("127.0.0.1", port)).await {
            Ok(socket) => socket,
            Err(_) => {
                self.set_status(ListenerStatus::PortInUse { port });
                return;
            }
        };
        let bound = socket.local_addr().map_or(port, |addr| addr.port());
        let app = Router::new()
            .route("/", post(accept))
            .with_state(self.shared.clone());
        *task = Some(tokio::spawn(async move {
            let _ = axum::serve(socket, app).await;
        }));
        self.set_status(ListenerStatus::Listening { port: bound });
    }

    pub async fn stop(&self) {
        if let Some(running) = self.task.lock().await.take() {
            running.abort();
            let _ = running.await;
        }
        self.set_status(ListenerStatus::Stopped);
    }
}

/// Replies once the body is read, then does the work in the background.
async fn accept(State(shared): State<Arc<Shared>>, body: Bytes) -> StatusCode {
    let task: Task = match serde_json::from_slice(&body) {
        Ok(task) => task,
        Err(error) => {
            (shared.on_received)(Received::Invalid(format!(
                "the request body is not Competitive Companion JSON: {error}"
            )));
            return StatusCode::BAD_REQUEST;
        }
    };
    tokio::spawn(async move {
        let outcome = match receive(&shared.pool, &shared.default_root, &task).await {
            Ok(folder) => Received::Folder {
                folder: Box::new(folder),
                open_editor: task.opens_editor(),
            },
            Err(Error::Validation { message, .. }) => Received::Rejected(message),
            Err(error) => Received::Failed(format!(
                "could not make the folder for {}: {error}",
                task.url
            )),
        };
        (shared.on_received)(outcome);
    });
    StatusCode::OK
}
