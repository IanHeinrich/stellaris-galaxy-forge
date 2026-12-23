//! Receives bug reports from Stellaris Galaxy Forge, keeps them on disk and opens an issue in
//! a private repository for each. README.md has the limits and how to run it.

mod check;
pub mod clock;
pub mod config;
mod issue;
mod refusal;
mod report;
mod routes;
mod serve;
mod state;
mod store;
mod upkeep;
mod upload;

use std::net::SocketAddr;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use tokio::net::TcpListener;
use tokio::sync::Notify;
use tokio::task::JoinHandle;

use crate::clock::Clock;
use crate::config::Config;
use crate::state::State;
use crate::store::Store;

const OUTGOING_TIME: Duration = Duration::from_secs(15);

struct App {
    config: Config,
    clock: Clock,
    store: Store,
    state: Mutex<State>,
    http: reqwest::Client,
    /// Woken when a report may have become due for its issue.
    wake: Notify,
}

impl App {
    fn now(&self) -> u64 {
        (self.clock)()
    }

    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Free disk space above the margin.
    fn disk(&self) -> u64 {
        let margin = self.config.limits.min_free_disk;
        self.store.free_disk().saturating_sub(margin)
    }
}

pub struct Server {
    pub address: SocketAddr,
    accepting: serve::Accepting,
    issues: JoinHandle<()>,
    upkeep: JoinHandle<()>,
}

impl Server {
    pub async fn start(config: Config, clock: Clock) -> Result<Self, String> {
        let http = reqwest::Client::builder()
            .user_agent("forge-reports")
            .timeout(OUTGOING_TIME)
            // A followed redirect turns the POST that makes an issue into a GET.
            .redirect(reqwest::redirect::Policy::none())
            .build()
            .map_err(|error| format!("the HTTP client did not start: {error}"))?;

        let data = config.data.display();
        let on_data = |error| format!("the data folder {data} can't be used: {error}");
        let store = Store::open(&config.data).map_err(on_data)?;
        let now = clock();
        let survey = store.survey(now).map_err(on_data)?;
        println!(
            "{} reports today, {} bytes of files held, {} reports without an issue",
            survey.reports_today,
            survey.held_bytes,
            survey.without_issue.len()
        );

        let listener = TcpListener::bind(config.listen)
            .await
            .map_err(|error| format!("can't listen on {}: {error}", config.listen))?;
        let address = listener.local_addr().map_err(|error| error.to_string())?;
        println!("listening on {address}");

        let app = Arc::new(App {
            state: Mutex::new(State::new(config.limits.clone(), now, survey)),
            config,
            clock,
            store,
            http,
            wake: Notify::new(),
        });
        Ok(Self {
            address,
            accepting: serve::accept(listener, routes::router(app.clone()), &app.config.limits),
            issues: tokio::spawn(issue::work(app.clone())),
            upkeep: tokio::spawn(upkeep::work(app)),
        })
    }

    /// Returns only if a part of the server has died, when a restart is all that helps.
    pub async fn failed(&mut self) {
        tokio::select! {
            _ = &mut self.issues => {}
            _ = &mut self.upkeep => {}
            () = self.accepting.failed() => {}
        }
    }

    /// Takes no new connections and gives the open ones a moment to finish.
    pub async fn stop(self) {
        self.accepting.stop().await;
        for task in [self.issues, self.upkeep] {
            task.abort();
            let _ = task.await;
        }
    }
}
