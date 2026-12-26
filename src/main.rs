mod data;
mod error;

use askama::Template;
use data::ResumeData;
use error::Error;
use pagedom::{Engine, PdfStandard, RenderOptions};
use std::{fs, process};

fn run() -> Result<(), Error> {
    // TODO: read from arguments.
    let filepath = String::from("./data/golang.json");

    // render html template.
    let data = ResumeData::load(&filepath)?;
    let html = data.render().map_err(|e| Error::TemplateRenderError(e))?;

    // render pdf.
    let engine = Engine::new();
    let opts = RenderOptions {
        pdf_standard: PdfStandard::PdfUa1,
        ..RenderOptions::default()
    };
    let pdf_bytes = engine
        .render_html_with(&html, &opts)
        .map_err(|e| Error::PdfRenderError(e))?;

    // write to disk.
    fs::write("resume.pdf", pdf_bytes).map_err(|e| Error::PdfWriteError(e))?;
    Ok(())
}

fn main() {
    if let Err(e) = run() {
        eprintln!("error: {}", e);
        process::exit(1);
    }
}
