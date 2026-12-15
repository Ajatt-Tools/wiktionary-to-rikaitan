use std::{
    fs::{self},
    path::PathBuf,
};

use anyhow::Result;
use rikaigloss::{Glossary, GlossaryInfo, Writer, formats::stardict::StardictFormat};

use crate::{
    cli::Options, dict::writer::build_entries, models::rikaitan::RikaitanDict, path::PathManager,
};

mod renderer;
use renderer::StardictRenderer;

pub fn write_stardict(_: &Options, pm: &PathManager, ydict: RikaitanDict) -> Result<PathBuf> {
    let dir_in_stage = pm.dir_in_stage("stardict");
    _ = fs::create_dir_all(&dir_in_stage);

    let dict_name = pm.dict_name_expanded();
    let ifo_path = dir_in_stage.join(format!("{dict_name}.ifo"));
    let glossary = build_glossary(&dict_name, ydict);

    StardictFormat.write(&ifo_path, &glossary)?;

    Ok(dir_in_stage)
}

// Build a Glossary out of the html rendered by StardictRenderer
fn build_glossary(dict_name: &str, ydict: RikaitanDict) -> Glossary {
    // We don't need to sort entries it since rikaigloss does it on write:
    // https://github.com/Ajatt-Tools/rikaigloss/blob/29add6978367b551ac843a5e6bdb5865e012ff71/src/formats/stardict/writer.rs#L71-L75
    let entries = build_entries::<StardictRenderer>(ydict);

    let mut info = GlossaryInfo::new();
    info.insert("name", dict_name.to_string());
    info.insert("sametypesequence", "h".to_string());

    Glossary {
        entries,
        info,
        ..Default::default()
    }
}
