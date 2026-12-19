use std::fs;
use std::path::{Path, PathBuf};

use crate::local::{self, Repo};
use crate::plan;

/// Each folder under `workshop/locales/` with Steam's API codes for the
/// languages its page goes to.
const LANGUAGES: [(&str, &[&str]); 9] = [
    ("de", &["german"]),
    ("es", &["spanish", "latam"]),
    ("fr", &["french"]),
    ("ja", &["japanese"]),
    ("ko", &["koreana"]),
    ("pl", &["polish"]),
    ("pt-BR", &["brazilian", "portuguese"]),
    ("ru", &["russian"]),
    ("zh-Hans", &["schinese"]),
];

pub struct Translation {
    pub tag: &'static str,
    pub languages: &'static [&'static str],
    pub title: String,
    pub description: String,
}

/// The translated pages, and the English page they were translated from.
pub struct Translations {
    source: String,
    pub pages: Vec<Translation>,
}

impl Translations {
    pub fn read(repo: &Repo) -> Result<Translations, String> {
        let dir = repo.locales_dir();
        let entries =
            fs::read_dir(&dir).map_err(|e| format!("cannot list {}: {e}", dir.display()))?;
        let mut folders: Vec<PathBuf> = entries
            .filter_map(|entry| entry.ok().map(|entry| entry.path()))
            .filter(|path| path.is_dir())
            .collect();
        folders.sort();
        Ok(Translations {
            source: local::read_description(&dir.join("source.bbcode"))?,
            pages: folders
                .iter()
                .map(|folder| read_page(folder))
                .collect::<Result<_, _>>()?,
        })
    }

    pub fn validate(&self) -> Result<(), String> {
        for page in &self.pages {
            local::validate_title(&format!("locales/{}/title.txt", page.tag), &page.title)?;
            let file = format!("locales/{}/description.bbcode", page.tag);
            local::validate_description(&file, &page.description)?;
            validate_markup(&file, &page.description, &self.source)?;
        }
        Ok(())
    }
}

fn read_page(folder: &Path) -> Result<Translation, String> {
    let name = folder.file_name().unwrap_or_default().to_string_lossy();
    let Some(&(tag, languages)) = LANGUAGES.iter().find(|(tag, _)| *tag == name) else {
        return Err(format!(
            "workshop/locales/{name} is not one of the languages {}",
            LANGUAGES.map(|(tag, _)| tag).join(", ")
        ));
    };
    Ok(Translation {
        tag,
        languages,
        title: local::read_title(&folder.join("title.txt"))?,
        description: local::read_description(&folder.join("description.bbcode"))?,
    })
}

fn validate_markup(file: &str, description: &str, source: &str) -> Result<(), String> {
    let (found, expected) = (plan::markup(description), plan::markup(source));
    let Some(i) = (0..found.len().max(expected.len())).find(|&i| found.get(i) != expected.get(i))
    else {
        return Ok(());
    };
    let shown = |markup: &[&str]| markup.get(i).map_or("no more tags", |&m| m).to_string();
    Err(format!(
        "{file} has {} where source.bbcode has {}",
        shown(&found),
        shown(&expected)
    ))
}

#[cfg(test)]
mod tests {
    use std::time::{SystemTime, UNIX_EPOCH};

    use super::*;

    const SOURCE: &str = "[b]Hello[/b] [url=https://example.com/a]a[/url]\n\
                          [list]\n[*]One\n[/list]\n[img]https://example.com/b.gif[/img]\n";

    struct TempRepo(Repo);

    impl TempRepo {
        fn new(name: &str) -> TempRepo {
            let nanos = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos();
            let root = std::env::temp_dir().join(format!(
                "sgf-workshop-locales-{}-{name}-{nanos}",
                std::process::id()
            ));
            let repo = TempRepo(Repo { root });
            repo.write("source.bbcode", SOURCE);
            repo
        }

        fn write(&self, file: &str, text: &str) {
            let path = self.0.locales_dir().join(file);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, text).unwrap();
        }

        fn page(&self, tag: &str, title: &str, description: &str) {
            self.write(&format!("{tag}/title.txt"), title);
            self.write(&format!("{tag}/description.bbcode"), description);
        }

        fn validated(&self) -> Result<Translations, String> {
            let translations = Translations::read(&self.0)?;
            translations.validate()?;
            Ok(translations)
        }

        fn error(&self) -> String {
            self.validated().err().expect("the locales are refused")
        }
    }

    impl Drop for TempRepo {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0.root);
        }
    }

    #[test]
    fn reads_each_folder_and_sends_spanish_to_both_codes() {
        let repo = TempRepo::new("reads");
        repo.page("es", "Hola\r\n", &SOURCE.replace("Hello", "Hola"));
        repo.page("de", "Hallo\n", &SOURCE.replace('\n', "\r\n"));
        let pages = repo.validated().unwrap().pages;
        let read: Vec<_> = pages
            .iter()
            .map(|page| (page.tag, page.languages, page.title.as_str()))
            .collect();
        assert_eq!(
            read,
            [
                ("de", &["german"][..], "Hallo"),
                ("es", &["spanish", "latam"][..], "Hola")
            ]
        );
        assert_eq!(pages[0].description, SOURCE);
    }

    #[test]
    fn an_unknown_folder_is_an_error() {
        let repo = TempRepo::new("unknown");
        repo.page("pt", "Olá", SOURCE);
        assert_eq!(
            repo.error(),
            "workshop/locales/pt is not one of the languages de, es, fr, ja, ko, pl, pt-BR, ru, zh-Hans"
        );
    }

    #[test]
    fn a_missing_file_is_an_error() {
        let repo = TempRepo::new("no-title");
        repo.write("de/description.bbcode", SOURCE);
        assert!(repo.error().contains("title.txt"));

        let repo = TempRepo::new("no-description");
        repo.write("de/title.txt", "Hallo");
        assert!(repo.error().contains("description.bbcode"));
    }

    #[test]
    fn sizes_are_counted_in_bytes() {
        let repo = TempRepo::new("title-size");
        repo.page("ru", &"Ж".repeat(64), SOURCE);
        assert!(repo.validated().is_ok());
        repo.page("ru", &"Ж".repeat(65), SOURCE);
        assert_eq!(
            repo.error(),
            "locales/ru/title.txt is 130 bytes in UTF-8, more than Steam's 128"
        );

        let repo = TempRepo::new("description-size");
        repo.page("ja", "銀河", &format!("{SOURCE}{}", "銀".repeat(2700)));
        assert_eq!(
            repo.error(),
            format!(
                "locales/ja/description.bbcode is {} bytes in UTF-8, more than Steam's 7999",
                SOURCE.len() + 8100
            )
        );
    }

    #[test]
    fn tags_and_urls_must_match_the_source() {
        let repo = TempRepo::new("tags");
        repo.page("fr", "Bonjour", &SOURCE.replace("[/list]\n", ""));
        assert_eq!(
            repo.error(),
            "locales/fr/description.bbcode has [img] where source.bbcode has [/list]"
        );

        repo.page("fr", "Bonjour", &SOURCE.replace("b.gif", "c.gif"));
        assert_eq!(
            repo.error(),
            "locales/fr/description.bbcode has https://example.com/c.gif \
             where source.bbcode has https://example.com/b.gif"
        );

        repo.page("fr", "Bonjour", &format!("{SOURCE}[b]"));
        assert_eq!(
            repo.error(),
            "locales/fr/description.bbcode has [b] where source.bbcode has no more tags"
        );
    }

    #[test]
    fn the_translations_in_the_repo_are_valid() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        Translations::read(&Repo { root })
            .unwrap()
            .validate()
            .unwrap();
    }
}
