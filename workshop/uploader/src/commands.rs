use std::collections::BTreeSet;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use crate::changelog::{self, Version};
use crate::content::Content;
use crate::local::{LocalFiles, Repo, image_extension};
use crate::plan::{self, LanguagePlan, Page, Plan};
use crate::state::UploadedState;
use crate::steam::{LiveItem, Steam, Submitted, Update};
use crate::translations::Translations;

const LEGAL_AGREEMENT_URL: &str = "https://steamcommunity.com/sharedfiles/workshoplegalagreement";
const LARGE_EMBEDDED_IMAGE_BYTES: u64 = 5 * 1024 * 1024;

pub fn pull(repo: &Repo, item: u64, force: bool) -> Result<(), String> {
    let live = Steam::connect()?.fetch_item(item)?;
    let pulled = download_page(repo, &live)?;
    let stale = stale_files(repo, &live, &pulled)?;

    let conflicts: Vec<String> = pulled
        .iter()
        .filter(|file| file.differs_from_disk())
        .map(|file| &file.path)
        .chain(&stale)
        .filter(|path| path.exists())
        .map(|path| shown(repo, path))
        .collect();
    if !force && !conflicts.is_empty() {
        return Err(format!(
            "pull would change or remove {}; pass --force to replace them",
            conflicts.join(", ")
        ));
    }

    for path in &stale {
        remove(path)?;
        println!("removed {}", shown(repo, path));
    }
    let dir = repo.carousel_dir();
    fs::create_dir_all(&dir).map_err(|e| format!("cannot create {}: {e}", dir.display()))?;
    for file in &pulled {
        if file.differs_from_disk() {
            write(&file.path, &file.bytes)?;
            println!("wrote {}", shown(repo, &file.path));
        } else {
            println!("unchanged {}", shown(repo, &file.path));
        }
    }
    if live.preview_url.is_none() {
        println!("the item has no main preview");
    }
    let skipped = live.previews.iter().filter(|p| !p.is_image).count();
    if skipped > 0 {
        println!("skipped {skipped} video preview(s)");
    }
    Ok(())
}

struct PulledFile {
    path: PathBuf,
    bytes: Vec<u8>,
    is_text: bool,
}

impl PulledFile {
    fn differs_from_disk(&self) -> bool {
        match fs::read(&self.path) {
            Ok(existing) if self.is_text => {
                plan::normalise(&String::from_utf8_lossy(&existing))
                    != plan::normalise(&String::from_utf8_lossy(&self.bytes))
            }
            Ok(existing) => existing != self.bytes,
            Err(_) => true,
        }
    }
}

fn download_page(repo: &Repo, live: &LiveItem) -> Result<Vec<PulledFile>, String> {
    let mut pulled = vec![
        PulledFile {
            path: repo.title_path(),
            bytes: format!(
                "{}
",
                live.title
            )
            .into_bytes(),
            is_text: true,
        },
        PulledFile {
            path: repo.description_path(),
            bytes: live.description.replace("\r\n", "\n").into_bytes(),
            is_text: true,
        },
    ];
    if let Some(url) = &live.preview_url {
        let (bytes, extension) = download_image(url, "the main preview")?;
        pulled.push(PulledFile {
            path: repo.workshop().join(format!("preview.{extension}")),
            bytes,
            is_text: false,
        });
    }
    let images = live.previews.iter().filter(|preview| preview.is_image);
    let downloaded = (1..)
        .zip(images)
        .map(|(number, preview)| download_image(&preview.url, &format!("carousel image {number}")))
        .collect::<Result<Vec<_>, _>>()?;
    let local = repo
        .carousel()?
        .into_iter()
        .map(|path| {
            let bytes =
                fs::read(&path).map_err(|e| format!("cannot read {}: {e}", path.display()))?;
            let name = path
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned();
            Ok((name, bytes))
        })
        .collect::<Result<Vec<_>, String>>()?;
    let names = carousel_names(&downloaded, &local);
    for ((bytes, _), name) in downloaded.into_iter().zip(names) {
        pulled.push(PulledFile {
            path: repo.carousel_dir().join(name),
            bytes,
            is_text: false,
        });
    }
    Ok(pulled)
}

/// A downloaded image keeps the name of a byte-identical local file, and any
/// other takes `NN-preview.<ext>` for its position. If those names would not
/// sort into Steam's order, every image takes the `NN-preview` name.
fn carousel_names(downloaded: &[(Vec<u8>, &str)], local: &[(String, Vec<u8>)]) -> Vec<String> {
    let numbered = |number: usize, extension: &str| format!("{number:02}-preview.{extension}");
    let mut unclaimed: Vec<&(String, Vec<u8>)> = local.iter().collect();
    let names: Vec<String> = (1..)
        .zip(downloaded)
        .map(|(number, (bytes, extension))| {
            match unclaimed
                .iter()
                .position(|(_, local_bytes)| local_bytes == bytes)
            {
                Some(i) => unclaimed.remove(i).0.clone(),
                None => numbered(number, extension),
            }
        })
        .collect();
    if names.windows(2).all(|pair| pair[0] < pair[1]) {
        return names;
    }
    (1..)
        .zip(downloaded)
        .map(|(number, (_, extension))| numbered(number, extension))
        .collect()
}

fn stale_files(
    repo: &Repo,
    live: &LiveItem,
    pulled: &[PulledFile],
) -> Result<Vec<PathBuf>, String> {
    let mut local = repo.carousel()?;
    if live.preview_url.is_some() {
        local.extend(repo.previews()?);
    }
    Ok(local
        .into_iter()
        .filter(|path| pulled.iter().all(|file| &file.path != path))
        .collect())
}

pub fn init(repo: &Repo, item: u64, force: bool) -> Result<(), String> {
    let files = LocalFiles::read(repo)?;
    files.validate()?;
    let state = files.state(&repo.version()?)?;

    let steam = Steam::connect()?;
    if let Some(existing) = steam.fetch_item(item)?.metadata
        && !force
    {
        return Err(format!(
            "the item already has metadata ({existing}); pass --force to replace it"
        ));
    }
    let metadata = state.to_json();
    println!("metadata: {metadata}");
    let update = Update {
        metadata: Some(metadata),
        ..Update::default()
    };
    report(steam.submit(item, &update)?)
}

pub fn push(repo: &Repo, item: u64, mode: PushMode, force: bool) -> Result<(), String> {
    let files = LocalFiles::read(repo)?;
    files.validate()?;
    let translations = Translations::read(repo)?;
    translations.validate()?;
    let mut descriptions = vec![files.description.as_str()];
    descriptions.extend(translations.pages.iter().map(|p| p.description.as_str()));
    check_embedded_images(&descriptions)?;
    let local_state = files.state(&repo.version()?)?;

    let steam = Steam::connect()?;
    let live = steam.fetch_item(item)?;
    let metadata = live
        .metadata
        .as_deref()
        .ok_or("the item has no upload state in its metadata; run `init` first")?;
    let live_state = UploadedState::from_json(metadata)?;

    let plan = plan::plan(
        &Page {
            title: &live.title,
            description: &live.description,
            state: &live_state,
        },
        &Page {
            title: &files.title,
            description: &files.description,
            state: &local_state,
        },
        force,
    )?;
    let (change_note, content) = match plan.version_moved {
        Some((since, current)) => (
            Some(changelog::change_note(
                &repo.changelog()?,
                since,
                current,
                has_release(current),
            )?),
            Some((Content::read(repo, &files.preview)?, current)),
        ),
        None => (None, None),
    };
    let languages = plan::plan_languages(&translations.pages, force, |language| {
        steam.fetch_text(item, language)
    })?;
    print_decisions(&plan, &live, &files);
    print_languages(&languages);

    let uploads: Vec<&LanguagePlan> = languages.iter().filter(|plan| plan.upload).collect();
    if plan.is_empty() && uploads.is_empty() {
        println!("Nothing to upload");
        return Ok(());
    }
    match &change_note {
        Some(note) => println!("change note:\n{note}"),
        None => println!("change note: none"),
    }
    if let Some((_, version)) = &content {
        println!("{}", Content::describe(*version));
    }
    match mode {
        PushMode::DryRun => {
            println!("Dry run: nothing submitted");
            return Ok(());
        }
        PushMode::Ask if !confirm("Upload these changes to the Workshop?")? => {
            println!("Nothing submitted");
            return Ok(());
        }
        _ => {}
    }
    if !plan.is_empty() {
        let staged = content
            .as_ref()
            .map(|(content, version)| content.stage(*version))
            .transpose()?;
        let mut update = update_for(&plan, &live, &files, change_note);
        update.content = staged.as_ref().map(|staged| staged.dir.clone());
        if let Some(removal) = carousel_removal(&mut update, metadata) {
            println!("Removing the live carousel first");
            report(steam.submit(item, &removal)?)?;
        }
        report(steam.submit(item, &update)?)?;
    }
    push_languages(&steam, item, &uploads)
}

fn push_languages(steam: &Steam, item: u64, uploads: &[&LanguagePlan]) -> Result<(), String> {
    let (uploaded, failed) =
        submit_languages(uploads, |update| report(steam.submit(item, update)?));
    for plan in uploaded {
        let language = plan.language;
        match steam.fetch_text(item, language) {
            Ok(live) if plan::is_live(plan.page, &live) => {
                println!("{language}: the live text matches");
            }
            Ok(_) => println!(
                "warning: {language}: the live text does not match locales/{}",
                plan.page.tag
            ),
            Err(e) => println!("warning: {language}: cannot read the live text back: {e}"),
        }
    }
    if failed.is_empty() {
        Ok(())
    } else {
        Err(format!("not uploaded: {}", failed.join(", ")))
    }
}

/// Submits each language in an update of its own, going on past a failure.
/// Returns the plans that went up and the languages that failed.
fn submit_languages<'a>(
    uploads: &[&'a LanguagePlan<'a>],
    mut submit: impl FnMut(&Update) -> Result<(), String>,
) -> (Vec<&'a LanguagePlan<'a>>, Vec<&'static str>) {
    let mut uploaded = Vec::new();
    let mut failed = Vec::new();
    for &plan in uploads {
        println!("{}:", plan.language);
        let update = Update {
            language: Some(plan.language),
            title: Some(plan.page.title.clone()),
            description: Some(plan.page.description.clone()),
            ..Update::default()
        };
        match submit(&update) {
            Ok(()) => uploaded.push(plan),
            Err(e) => {
                eprintln!("error: {}: {e}", plan.language);
                failed.push(plan.language);
            }
        }
    }
    (uploaded, failed)
}

/// Moves a carousel replacement's removals into an update of their own, to submit
/// before the rest. In one update, Steam drops an added image that matches one the
/// same update removes. The removal keeps the live metadata, so if the second update
/// fails, the next push still plans the carousel.
fn carousel_removal(update: &mut Update, live_metadata: &str) -> Option<Update> {
    if update.remove_previews.is_empty() || update.add_previews.is_empty() {
        return None;
    }
    Some(Update {
        remove_previews: std::mem::take(&mut update.remove_previews),
        metadata: Some(live_metadata.to_string()),
        ..Update::default()
    })
}

/// Posts one change note per released version from `from` up to the version
/// the item's metadata records, oldest first, so Steam lists them newest on top.
pub fn backfill(repo: &Repo, item: u64, from: Version, mode: PushMode) -> Result<(), String> {
    let changelog = repo.changelog()?;
    let content = Content::read(repo, &LocalFiles::read(repo)?.preview)?;
    let steam = Steam::connect()?;
    let metadata = steam
        .fetch_item(item)?
        .metadata
        .ok_or("the item has no upload state in its metadata; run `init` first")?;
    let recorded = UploadedState::from_json(&metadata)?.version;
    let to = Version::parse(&recorded)
        .ok_or_else(|| format!("the metadata version {recorded:?} is not x.y.z"))?;

    let versions = changelog::versions_between(&changelog, from, to);
    if versions.is_empty() {
        println!("No released versions from {from} to {to}");
        return Ok(());
    }
    let notes = versions
        .iter()
        .map(|&version| changelog::version_note(&changelog, version, has_release(version)))
        .collect::<Result<Vec<_>, _>>()?;
    for (i, (version, note)) in versions.iter().zip(&notes).enumerate() {
        println!("change note {} of {}:\n{note}", i + 1, notes.len());
        println!("{}\n", Content::describe(*version));
    }
    match mode {
        PushMode::DryRun => {
            println!("Dry run: nothing submitted");
            return Ok(());
        }
        PushMode::Ask if !confirm(&format!("Post these {} change notes?", notes.len()))? => {
            println!("Nothing submitted");
            return Ok(());
        }
        _ => {}
    }
    for (version, note) in versions.iter().zip(notes) {
        println!("{version}:");
        let staged = content.stage(*version)?;
        let update = Update {
            metadata: Some(metadata.clone()),
            change_note: Some(note),
            content: Some(staged.dir.clone()),
            ..Update::default()
        };
        report(steam.submit(item, &update)?)?;
    }
    Ok(())
}

/// Whether `version` has a GitHub release page. A failed request other than a status
/// answer is taken as no release, with a warning, since the note then loses its link.
fn has_release(version: Version) -> bool {
    let url = changelog::release_url(version);
    match ureq::head(&url).call() {
        Ok(_) => true,
        Err(ureq::Error::StatusCode(_)) => false,
        Err(e) => {
            println!("warning: could not reach {url} ({e}); the change note has no release link");
            false
        }
    }
}

#[derive(Clone, Copy)]
pub enum PushMode {
    Ask,
    Yes,
    DryRun,
}

fn confirm(question: &str) -> Result<bool, String> {
    print!("{question} [y/N] ");
    io::stdout().flush().map_err(|e| e.to_string())?;
    let mut answer = String::new();
    io::stdin()
        .read_line(&mut answer)
        .map_err(|e| format!("cannot read the answer: {e}"))?;
    Ok(matches!(answer.trim(), "y" | "Y" | "yes"))
}

fn update_for(
    plan: &Plan,
    live: &LiveItem,
    files: &LocalFiles,
    change_note: Option<String>,
) -> Update {
    let mut update = Update {
        title: plan.title.then(|| files.title.clone()),
        description: plan.description.then(|| files.description.clone()),
        preview: plan.preview.then(|| files.preview.clone()),
        metadata: Some(plan.new_state.to_json()),
        change_note,
        ..Update::default()
    };
    if plan.carousel {
        update.remove_previews = live_image_indices(live);
        update.remove_previews.reverse();
        update.add_previews = files.carousel.clone();
    }
    update
}

fn live_image_indices(live: &LiveItem) -> Vec<u32> {
    let mut indices: Vec<u32> = live
        .previews
        .iter()
        .filter(|preview| preview.is_image)
        .map(|preview| preview.index)
        .collect();
    indices.sort_unstable();
    indices
}

fn print_decisions(plan: &Plan, live: &LiveItem, files: &LocalFiles) {
    if plan.title {
        println!("title: upload ({:?} -> {:?})", live.title, files.title);
    } else {
        println!("title: unchanged");
    }
    println!(
        "description: {}",
        if plan.description {
            "upload"
        } else {
            "unchanged"
        }
    );
    println!(
        "preview: {}",
        if plan.preview { "upload" } else { "unchanged" }
    );
    if plan.carousel {
        println!(
            "carousel: remove {} live image(s), add {} local image(s)",
            live_image_indices(live).len(),
            files.carousel.len()
        );
    } else {
        println!("carousel: unchanged");
    }
    match plan.version_moved {
        Some((since, current)) => println!("version: {since} -> {current}"),
        None => println!("version: unchanged ({})", plan.new_state.version),
    }
}

fn print_languages(languages: &[LanguagePlan]) {
    for plan in languages {
        println!(
            "{} (locales/{}): {}",
            plan.language,
            plan.page.tag,
            if plan.upload { "upload" } else { "unchanged" }
        );
    }
}

fn report(submitted: Submitted) -> Result<(), String> {
    let ok = submitted.is_ok();
    let outcome = if ok { " (OK)" } else { "" };
    println!("Steam answered EResult {}{outcome}", submitted.result);
    if submitted.needs_legal_agreement {
        println!(
            "Accept the Workshop legal agreement before the page shows: {LEGAL_AGREEMENT_URL}"
        );
    }
    if !ok {
        return Err(format!("the update failed: EResult {}", submitted.result));
    }
    Ok(())
}

fn check_embedded_images(descriptions: &[&str]) -> Result<(), String> {
    let urls: BTreeSet<&str> = descriptions
        .iter()
        .flat_map(|description| plan::embedded_images(description))
        .collect();
    for url in urls {
        let response = ureq::head(url)
            .call()
            .map_err(|e| format!("embedded image {url} did not load: {e}"))?;
        let status = response.status().as_u16();
        let header = |name: &str| {
            response
                .headers()
                .get(name)
                .and_then(|value| value.to_str().ok())
                .map(str::to_string)
        };
        let content_type = header("content-type").unwrap_or_default();
        if status != 200 || !content_type.starts_with("image/") {
            return Err(format!(
                "embedded image {url} answered {status} with content type {content_type:?}"
            ));
        }
        let size = header("content-length").and_then(|value| value.parse::<u64>().ok());
        if let Some(size) = size.filter(|&size| size > LARGE_EMBEDDED_IMAGE_BYTES) {
            println!("warning: embedded image {url} is {size} bytes, over 5 MB");
        }
    }
    Ok(())
}

fn download_image(url: &str, what: &str) -> Result<(Vec<u8>, &'static str), String> {
    let bytes = ureq::get(url)
        .call()
        .and_then(|response| response.into_body().read_to_vec())
        .map_err(|e| format!("cannot download {what} ({url}): {e}"))?;
    let extension = image_extension(&bytes).ok_or_else(|| {
        format!("{what} ({url}) is not a PNG, JPEG or GIF image, so push could not upload it back")
    })?;
    Ok((bytes, extension))
}

fn write(path: &Path, bytes: &[u8]) -> Result<(), String> {
    fs::write(path, bytes).map_err(|e| format!("cannot write {}: {e}", path.display()))
}

fn remove(path: &Path) -> Result<(), String> {
    fs::remove_file(path).map_err(|e| format!("cannot remove {}: {e}", path.display()))
}

fn shown(repo: &Repo, path: &Path) -> String {
    path.strip_prefix(&repo.root)
        .unwrap_or(path)
        .display()
        .to_string()
        .replace('\\', "/")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::translations::Translation;

    fn image(bytes: &str, extension: &'static str) -> (Vec<u8>, &'static str) {
        (bytes.as_bytes().to_vec(), extension)
    }

    fn local(name: &str, bytes: &str) -> (String, Vec<u8>) {
        (name.to_string(), bytes.as_bytes().to_vec())
    }

    #[test]
    fn identical_local_files_keep_their_names() {
        let downloaded = [
            image("hero", "gif"),
            image("galaxy", "png"),
            image("new", "png"),
            image("hero", "gif"),
        ];
        let local = [
            local("01-hero.gif", "hero"),
            local("02-galaxy.png", "galaxy"),
            local("03-old.png", "old"),
        ];
        assert_eq!(
            carousel_names(&downloaded, &local),
            [
                "01-hero.gif",
                "02-galaxy.png",
                "03-preview.png",
                "04-preview.gif"
            ]
        );
    }

    #[test]
    fn names_out_of_steam_order_are_all_numbered() {
        let downloaded = [image("galaxy", "png"), image("hero", "gif")];
        let local = [
            local("01-hero.gif", "hero"),
            local("02-galaxy.png", "galaxy"),
        ];
        assert_eq!(
            carousel_names(&downloaded, &local),
            ["01-preview.png", "02-preview.gif"]
        );
    }

    #[test]
    fn a_carousel_replacement_removes_the_live_images_first() {
        let mut update = Update {
            description: Some("new".into()),
            remove_previews: vec![1, 0],
            add_previews: vec!["01-hero.gif".into(), "02-galaxy.png".into()],
            metadata: Some("new state".into()),
            ..Update::default()
        };
        let removal = carousel_removal(&mut update, "live state").unwrap();
        assert_eq!(removal.remove_previews, [1, 0]);
        assert!(removal.add_previews.is_empty() && removal.description.is_none());
        assert_eq!(removal.metadata.as_deref(), Some("live state"));
        assert!(update.remove_previews.is_empty());
        assert_eq!(update.add_previews.len(), 2);
        assert_eq!(update.metadata.as_deref(), Some("new state"));
    }

    #[test]
    fn a_carousel_with_nothing_live_goes_up_in_one_update() {
        let mut update = Update {
            add_previews: vec!["01-hero.gif".into()],
            ..Update::default()
        };
        assert!(carousel_removal(&mut update, "live state").is_none());
    }

    #[test]
    fn a_failed_language_does_not_stop_the_others() {
        let page = Translation {
            tag: "es",
            languages: &["spanish", "latam"],
            title: "Título".into(),
            description: "Texto".into(),
        };
        let plans = ["spanish", "latam"].map(|language| LanguagePlan {
            language,
            page: &page,
            upload: true,
        });
        let mut submitted = Vec::new();
        let (uploaded, failed) = submit_languages(&[&plans[0], &plans[1]], |update| {
            assert_eq!(update.title.as_deref(), Some("Título"));
            assert_eq!(update.description.as_deref(), Some("Texto"));
            assert!(update.metadata.is_none() && update.change_note.is_none());
            assert!(update.content.is_none() && update.preview.is_none());
            assert!(update.add_previews.is_empty() && update.remove_previews.is_empty());
            submitted.push(update.language);
            if update.language == Some("spanish") {
                return Err("the update failed: EResult 2".into());
            }
            Ok(())
        });
        let uploaded: Vec<_> = uploaded.iter().map(|plan| plan.language).collect();
        assert_eq!(submitted, [Some("spanish"), Some("latam")]);
        assert_eq!((uploaded, failed), (vec!["latam"], vec!["spanish"]));
    }
}
