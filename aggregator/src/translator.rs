use crate::schema::translations;
use crate::{summarizer, transformer_client};
use crate::transformer::Doc;
use anyhow::{anyhow, Result};
use diesel::prelude::*;

// translate doc title and short content in one call, return false if doc is in English;
// long content stays in the original language, because the summarizer makes
// an English summary of it in one call (see docs/adr/0001-summarize-in-one-call.md)
pub fn apply(doc: &mut Doc) -> Result<bool> {
    if doc.lang == "en" {
        return Ok(false);
    }
    let (title, content) = if summarizer::applies(doc)? || doc.content.trim().is_empty() {
        (transformer_client::translate(&doc.title)?, doc.content.clone())
    } else {
        split(&transformer_client::translate(&join(&doc.title, &doc.content))?)?
    };
    doc.title = title;
    doc.content = content;
    doc.lang = "en".to_owned();
    Ok(true)
}

// put the title on the first line and the content after a blank line
fn join(title: &str, content: &str) -> String {
    format!("{}\n\n{}", title.replace('\n', " ").trim(), content.trim())
}

// get the title from the first line of the translation and the content from the rest
fn split(text: &str) -> Result<(String, String)> {
    let (title, content) = text
        .trim()
        .split_once('\n')
        .ok_or_else(|| anyhow!("Translation has no line break between title and content"))?;
    let (title, content) = (title.trim(), content.trim());
    if title.is_empty() || content.is_empty() {
        return Err(anyhow!("Translation has an empty title or content"));
    }
    Ok((title.to_owned(), content.to_owned()))
}

pub fn store(conn: &mut SqliteConnection, doc: &Doc) -> QueryResult<usize> {
    diesel::insert_into(translations::table)
        .values((
            translations::item_id.eq(doc.id),
            translations::title.eq(&doc.title),
            translations::content.eq(&doc.content),
            translations::lang.eq(&doc.lang),
        ))
        .execute(conn)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn join_puts_title_on_first_line() {
        assert_eq!(join(" Title\nmore ", "Para 1\n\nPara 2\n"), "Title more\n\nPara 1\n\nPara 2");
    }

    #[test]
    fn split_returns_title_and_content() {
        let (title, content) = split("Title\n\nPara 1\n\nPara 2\n").unwrap();
        assert_eq!(title, "Title");
        assert_eq!(content, "Para 1\n\nPara 2");
    }

    #[test]
    fn split_fails_without_content() {
        assert!(split("Title only").is_err());
        assert!(split("Title\n\n  ").is_err());
    }
}
