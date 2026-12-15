use std::{fmt, path::PathBuf};

use anyhow::Result;
use clap::ValueEnum;
use rikaigloss::{AltEntry, Definition, Entry};

use crate::{
    Map, Set,
    cli::{LangSpecs, Options},
    dict::{Dictionary, Intermediate},
    models::rikaitan::{DetailedDefinition, RikaitanDict},
    path::PathManager,
    utils::{CHECK_C, pretty_println_at_path},
};

mod debug_forms;
mod html;
mod mdict;
mod renderer;
mod rikaitan;
mod stardict;

use debug_forms::write_debug_forms;
use html::{write_html, write_test_html};
use mdict::write_mdict;
use rikaitan::{write_rikaitan, write_test_rikaitan};
use stardict::write_stardict;

pub const STYLES_CSS: &[u8] = include_bytes!("../../../assets/styles/styles.css");
pub const RIKAITAN_CSS: &[u8] = include_bytes!("../../../assets/styles/styles_rikaitan.css");

#[derive(ValueEnum, Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum WriterFormat {
    // Rikaitan zipped
    #[default]
    Rikaitan,
    // Write irs as json
    Ir,
    // Simple html that matches the Rikaitan structure
    Html,
    // Mdict format
    Mdict,
    // Stardict format
    Stardict,
    // Debug inflections (only useful for the main dict)
    DebugForms,

    // Simple html, no css
    #[value(skip)]
    TestHtml,
    // Rikaitan unzipped (json) + no metadata (index.json etc.)
    #[value(skip)]
    TestRikaitan,
    // Self::RikaitanSimple + Self::Ir
    #[value(skip)]
    TestRikaitanMain,
    // Skip writing (for benchmarking etc.)
    Skip,
}

impl fmt::Display for WriterFormat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Rikaitan => "rikaitan",
            Self::Ir => "ir",
            Self::Html => "html",
            Self::Mdict => "mdict",
            Self::Stardict => "stardict",
            Self::DebugForms => "debug-forms",
            Self::TestHtml => "test-html",
            Self::TestRikaitan => "test-rikaitan",
            Self::TestRikaitanMain => "test-rikaitan-main",
            Self::Skip => "skip",
        })
    }
}

impl WriterFormat {
    pub fn write<D: Dictionary>(
        self,
        dict: &D,
        langs: LangSpecs,
        opts: &Options,
        pm: &PathManager,
        irs: &D::I,
    ) -> Result<Option<PathBuf>> {
        let wrote_at_path = match self {
            Self::Rikaitan => write_rikaitan(
                langs.source,
                langs.target,
                opts,
                pm,
                dict.to_rikaitan(langs, irs),
            )?,
            Self::Ir => irs.write(pm)?,
            Self::Html => write_html(opts, pm, dict.to_rikaitan(langs, irs))?,
            Self::Mdict => write_mdict(opts, pm, dict.to_rikaitan(langs, irs))?,
            Self::Stardict => write_stardict(opts, pm, dict.to_rikaitan(langs, irs))?,
            Self::DebugForms => write_debug_forms(opts, pm, dict.to_rikaitan(langs, irs))?,

            // We don't need to pretty print a message for these.
            Self::TestHtml => {
                write_test_html(opts, pm, dict.to_rikaitan(langs, irs))?;
                return Ok(None);
            }
            Self::TestRikaitan => {
                write_test_rikaitan(opts, pm, dict.to_rikaitan(langs, irs))?;
                return Ok(None);
            }
            Self::TestRikaitanMain => {
                irs.write(pm)?;
                write_test_rikaitan(opts, pm, dict.to_rikaitan(langs, irs))?;
                return Ok(None);
            }
            Self::Skip => return Ok(None),
        };

        if !opts.quiet {
            pretty_println_at_path(&format!("{CHECK_C} Wrote dict"), &wrote_at_path);
        }

        Ok(Some(wrote_at_path))
    }
}

/// Render every entry of `ydict` with `R`.
fn build_entries<R: renderer::Renderer>(mut ydict: RikaitanDict) -> Vec<Entry> {
    let mut alts: Map<String, Set<String>> = Map::default();
    for entry in &ydict.term_bank_form {
        for def in &entry.definitions {
            let DetailedDefinition::Inflection((from, _tags)) = def else {
                panic!("forms must be made from inflections");
            };
            let terms = alts.entry(from.clone()).or_default();
            if !terms.contains(&entry.term) {
                terms.insert(entry.term.clone());
            }
        }
    }

    // Forms only exist as redirects on their lemma. A form whose lemma is missing is dropped.
    ydict.term_bank_form.clear();

    ydict
        .into_iter_flat()
        .map(|entry| {
            let alts = alts
                .swap_remove(entry.term())
                .unwrap_or_default()
                .into_iter()
                .map(AltEntry::only_term)
                .collect();
            Entry::new(
                entry.term().to_string(),
                Definition::Html(R::render_entry(&entry).into_string()),
            )
            .with_alts(alts)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::rikaitan::{TermBankEntry, TermBankEntryForm};

    struct Plain;
    impl renderer::Renderer for Plain {}

    fn lemma(term: &str) -> TermBankEntry {
        TermBankEntry::new(
            term.to_string(),
            String::new(),
            Vec::new(),
            String::new(),
            vec![DetailedDefinition::Text("def".to_string())],
        )
    }

    fn form(term: &str, of: &str) -> TermBankEntryForm {
        TermBankEntryForm::new(
            term.to_string(),
            String::new(),
            String::new(),
            vec![DetailedDefinition::Inflection((
                of.to_string(),
                vec!["past".to_string()],
            ))],
        )
    }

    fn alt_terms(entry: &Entry) -> Vec<&str> {
        entry.alts().iter().map(AltEntry::term).collect()
    }

    #[test]
    fn forms_are_redirects_on_their_lemma() {
        let ydict = RikaitanDict::new(
            vec![lemma("食べる"), lemma("行く")],
            vec![
                form("食べた", "食べる"),
                form("食べない", "食べる"),
                form("行った", "行く"),
                form("行った", "行う"),
            ],
            Vec::new(),
        );

        let entries = build_entries::<Plain>(ydict);

        let terms: Vec<_> = entries.iter().map(Entry::term).collect();
        assert_eq!(terms, ["食べる", "行く"]);
        assert_eq!(alt_terms(&entries[0]), ["食べた", "食べない"]);
        assert_eq!(alt_terms(&entries[1]), ["行った"]);
    }
}
