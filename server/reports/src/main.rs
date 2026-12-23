use std::io::{Read, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpStream};
use std::process::ExitCode;
use std::time::Duration;

use forge_reports::config::Config;
use forge_reports::{Server, clock};

/// Tokio starts up to 512 threads for file work, more than the container's limit on processes.
const FILE_THREADS: usize = 16;

fn main() -> ExitCode {
    let config = match Config::read(|name| std::env::var(name).ok()) {
        Ok(config) => config,
        Err(problem) => return fail(&problem),
    };
    let result = match std::env::args().nth(1).as_deref() {
        None => run(config),
        Some("health") => health(config.listen.port()),
        Some(_) => Err("the only argument is health, which asks a running server".to_owned()),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(problem) => fail(&problem),
    }
}

fn fail(problem: &str) -> ExitCode {
    eprintln!("forge-reports: {problem}");
    ExitCode::FAILURE
}

fn run(config: Config) -> Result<(), String> {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .max_blocking_threads(FILE_THREADS)
        .build()
        .map_err(|error| error.to_string())?
        .block_on(async {
            let mut server = Server::start(config, clock::system()).await?;
            tokio::select! {
                () = stop_signal() => {
                    println!("stopping");
                    server.stop().await;
                    Ok(())
                }
                () = server.failed() => Err("a background task ended".to_owned()),
            }
        })
}

#[cfg(unix)]
async fn stop_signal() {
    use tokio::signal::unix::{SignalKind, signal};
    match signal(SignalKind::terminate()) {
        Ok(mut terminate) => tokio::select! {
            _ = terminate.recv() => {}
            _ = tokio::signal::ctrl_c() => {}
        },
        Err(_) => {
            let _ = tokio::signal::ctrl_c().await;
        }
    }
}

#[cfg(not(unix))]
async fn stop_signal() {
    let _ = tokio::signal::ctrl_c().await;
}

/// The image has no shell or curl, so its health check runs this program.
fn health(port: u16) -> Result<(), String> {
    let ask = || -> std::io::Result<String> {
        let address = SocketAddr::from((Ipv4Addr::LOCALHOST, port));
        let time = Duration::from_secs(3);
        let mut stream = TcpStream::connect_timeout(&address, time)?;
        stream.set_read_timeout(Some(time))?;
        stream.write_all(b"GET /health HTTP/1.1\r\nHost: localhost\r\n\r\n")?;
        let mut answer = String::new();
        stream.read_to_string(&mut answer)?;
        Ok(answer)
    };
    match ask() {
        Ok(answer) if answer.starts_with("HTTP/1.1 200") => Ok(()),
        Ok(_) => Err("the server is not healthy".to_owned()),
        Err(error) => Err(format!("the server does not answer: {error}")),
    }
}
