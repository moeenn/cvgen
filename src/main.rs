mod data;
mod error;

use askama::Template;
use data::ResumeData;
use error::Error;
use pagedom::{Engine, PdfStandard, RenderOptions};
use std::{fs, process};

fn run() -> Result<(), Error> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let filepath = match args.get(0) {
        Some(p) => p,
        None => {
            return Err(Error::ArgMissingError);
        }
    };

    // render html template.
    let data = ResumeData::load(&filepath)?;
    println!("[INFO] data loaded");

    let html = data.render().map_err(|e| Error::TemplateRenderError(e))?;
    println!("[INFO] html template rendered");

    // render pdf.
    let engine = Engine::new();
    let opts = RenderOptions {
        pdf_standard: PdfStandard::PdfUa1,
        ..RenderOptions::default()
    };
    let pdf_bytes = engine
        .render_html_with(&html, &opts)
        .map_err(|e| Error::PdfRenderError(e))?;
    println!("[INFO] pdf content rendered");

    // write to disk.
    fs::write("Resume.pdf", pdf_bytes).map_err(|e| Error::PdfWriteError(e))?;
    println!("[INFO] pdf file written to disk");
    Ok(())
}

fn main() {
    if let Err(e) = run() {
        eprintln!("[ERROR] {}.", e);
        process::exit(1);
    }
}
