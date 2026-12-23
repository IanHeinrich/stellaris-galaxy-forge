//! The background task that forgets and deletes. It is apart from the one that makes issues, so it
//! goes on when GitHub hangs.

use std::sync::Arc;

use tokio::time::sleep;

use crate::App;
use crate::clock::HOUR;

pub async fn work(app: Arc<App>) {
    let mut next_clean_up = 0;
    let mut next_warning = 0;
    let mut next_full_warning = 0;
    loop {
        let now = app.now();
        app.state().sweep(now);
        if now >= next_clean_up {
            delete_old(&app, now).await;
            next_clean_up = now + HOUR;
        }
        if now >= next_warning && warn_when_stuck(&app, now) {
            next_warning = now + HOUR;
        }
        if now >= next_full_warning && warn_when_filling_up(&app) {
            next_full_warning = now + HOUR;
        }
        sleep(app.config.tick).await;
    }
}

fn warn_when_stuck(app: &App, now: u64) -> bool {
    let longest = app.state().longest_waiting();
    match longest {
        Some((folder, since, count)) if now.saturating_sub(since) > HOUR => {
            let hours = (now - since) / HOUR;
            eprintln!(
                "issues are stuck: {} has waited {hours} h for its issue, {count} in all are waiting",
                folder.number()
            );
            true
        }
        _ => false,
    }
}

fn warn_when_filling_up(app: &App) -> bool {
    let percent = app.state().held_percent();
    if percent < 80 {
        return false;
    }
    eprintln!("files are filling up: {percent}% of the space for them is used");
    true
}

async fn delete_old(app: &Arc<App>, now: u64) {
    let oldest = now.saturating_sub(app.config.limits.keep_reports);
    let deleting = app.clone();
    let deleted = tokio::task::spawn_blocking(move || deleting.store.delete_before(oldest)).await;
    match deleted {
        Ok(Ok(deleted)) => {
            for (folder, bytes) in deleted {
                println!("{}: deleted, too old", folder.name());
                app.state().deleted(&folder, bytes);
            }
        }
        Ok(Err(error)) => eprintln!("could not look for old reports: {error}"),
        Err(error) => eprintln!("could not look for old reports: {error}"),
    }
}
