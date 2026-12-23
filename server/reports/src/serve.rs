//! The accept loop. `axum::serve` has no limit on connections, no time limit for the headers and
//! drops an early answer when the client is still sending, so this runs hyper itself.

use std::sync::Arc;
use std::time::Duration;

use axum::Router;
use hyper::server::conn::http1;
use hyper_util::rt::{TokioIo, TokioTimer};
use hyper_util::service::TowerToHyperService;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::Semaphore;
use tokio::task::JoinHandle;
use tokio::time::{sleep, timeout};

use crate::config::Limits;

const READ_BUFFER: usize = 64 * 1024;
const LINGER: Duration = Duration::from_secs(2);
const STOP: Duration = Duration::from_secs(5);

pub struct Accepting {
    task: JoinHandle<()>,
    free: Arc<Semaphore>,
    all: u32,
}

pub fn accept(listener: TcpListener, router: Router, limits: &Limits) -> Accepting {
    let free = Arc::new(Semaphore::new(limits.connections));
    Accepting {
        task: tokio::spawn(run(listener, router, free.clone(), limits.request_time)),
        free,
        all: u32::try_from(limits.connections).unwrap_or(u32::MAX),
    }
}

impl Accepting {
    pub async fn failed(&mut self) {
        let _ = (&mut self.task).await;
    }

    pub async fn stop(self) {
        self.task.abort();
        let _ = self.task.await;
        let _ = timeout(STOP, self.free.acquire_many(self.all)).await;
    }
}

async fn run(listener: TcpListener, router: Router, free: Arc<Semaphore>, header_time: Duration) {
    while let Ok(permit) = free.clone().acquire_owned().await {
        let stream = match listener.accept().await {
            Ok((stream, _)) => stream,
            Err(error) => {
                eprintln!("could not accept a connection: {error}");
                sleep(Duration::from_millis(100)).await;
                continue;
            }
        };
        let router = router.clone();
        tokio::spawn(async move {
            connection(stream, router, header_time).await;
            drop(permit);
        });
    }
}

/// Serves one request. Without keep-alive, idle connections from the proxy can't use up the
/// limit, and the proxy never sends a request into a connection that is just closing.
async fn connection(stream: TcpStream, router: Router, header_time: Duration) {
    let served = http1::Builder::new()
        .timer(TokioTimer::new())
        .header_read_timeout(header_time)
        .keep_alive(false)
        .max_buf_size(READ_BUFFER)
        .serve_connection(TokioIo::new(stream), TowerToHyperService::new(router))
        .without_shutdown()
        .await;
    if let Ok(parts) = served {
        let _ = timeout(LINGER, drain(parts.io.into_inner())).await;
    }
}

/// Closing with unread bytes resets the connection, and the client can lose the answer that says
/// why its file was refused. So say goodbye first and throw away what still comes for a moment.
async fn drain(mut stream: TcpStream) -> std::io::Result<()> {
    stream.shutdown().await?;
    let mut buffer = [0; 8 * 1024];
    while stream.read(&mut buffer).await? > 0 {}
    Ok(())
}
