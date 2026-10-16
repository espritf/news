pub mod html;
pub mod rss;

use crate::schema::channels;
use crate::schema::items;
use anyhow::Result;
use chrono::NaiveDateTime;
use diesel::prelude::*;
use serde::Deserialize;

#[derive(Deserialize, Debug)]
pub struct Config {
    #[serde(flatten)]
    kind: Kind,
    /// Substrings stripped from item titles before saving (e.g. "(ВИДЕО)")
    #[serde(default)]
    title_remove: Vec<String>,
}

#[derive(Deserialize, Debug)]
#[serde(tag = "type", rename_all = "lowercase")]
#[allow(clippy::large_enum_variant)]
enum Kind {
    Rss(rss::Config),
    Html(html::Config),
}

#[derive(Debug, Insertable)]
pub struct Channel {
    pub title: String,
    pub link: String,
    pub language: String,
    pub last_build_date: Option<NaiveDateTime>,
}

#[derive(Debug, Clone, Insertable)]
pub struct Item {
    pub guid: String,
    pub title: String,
    pub link: String,
    pub pub_date: NaiveDateTime,
    pub tags: Option<String>,
}

pub struct Data {
    pub channel: Channel,
    pub items: Vec<Item>,
}

pub fn fetch(config: &Config) -> Result<Data> {
    let mut data = match &config.kind {
        Kind::Rss(s) => rss::fetch(s)?,
        Kind::Html(s) => html::fetch(s)?,
    };
    for item in &mut data.items {
        item.title = clean_title(&item.title, &config.title_remove);
    }
    Ok(data)
}

fn clean_title(title: &str, remove: &[String]) -> String {
    let title = remove
        .iter()
        .fold(title.to_string(), |title, pattern| title.replace(pattern.as_str(), ""));
    title.trim().to_string()
}
