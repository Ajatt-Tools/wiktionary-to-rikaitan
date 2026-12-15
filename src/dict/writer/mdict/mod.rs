use std::{
    fs::{self},
    path::PathBuf,
};

use anyhow::Result;
use rikaigloss::{
    DataEntry, Glossary, GlossaryInfo, Writer, css::merge_css_files, formats::mdict::MdictFormat,
};

use crate::{
    cli::Options,
    dict::writer::{RIKAITAN_CSS, STYLES_CSS, build_entries},
    models::rikaitan::RikaitanDict,
    path::PathManager,
};

mod renderer;
use renderer::MdictRenderer;

pub fn write_mdict(_: &Options, pm: &PathManager, ydict: RikaitanDict) -> Result<PathBuf> {
    let dir_in_stage = pm.dir_in_stage("mdict");
    _ = fs::create_dir_all(&dir_in_stage);

    let dict_name = pm.dict_name_expanded();
    let mdx_path = dir_in_stage.join(format!("{dict_name}.mdx"));
    let mut glossary = build_glossary(&dict_name, ydict);
    merge_css_files(&mut glossary);

    MdictFormat::default().write(&mdx_path, &glossary)?;

    Ok(dir_in_stage)
}

fn build_glossary(dict_name: &str, ydict: RikaitanDict) -> Glossary {
    let entries = build_entries::<MdictRenderer>(ydict);

    // In theory we could call this in rikaigloss
    let data_entries = vec![
        DataEntry::new("styles.css", STYLES_CSS.to_vec()),
        DataEntry::new("rikaitan.css", RIKAITAN_CSS.to_vec()),
    ];

    let mut info = GlossaryInfo::new();
    info.insert("name", dict_name.to_string());

    Glossary {
        entries,
        data_entries,
        info,
        ..Default::default()
    }
}
