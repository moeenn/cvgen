pub enum Error {
    ArgMissingError,
    FileReadError(std::io::Error),
    JsonLoadError(serde_json::Error),
    TemplateRenderError(askama::Error),
    PdfRenderError(pagedom::PagedomError),
    PdfWriteError(std::io::Error),
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}",
            match self {
                Error::ArgMissingError => format!("please provide a data json file to continue"),
                Error::FileReadError(e) => format!("failed to read input file: {}", e),
                Error::JsonLoadError(e) => format!("failed to load json file: {}", e),
                Error::TemplateRenderError(e) => format!("failed to render html template: {}", e),
                Error::PdfRenderError(e) => format!("failed to render pdf: {}", e),
                Error::PdfWriteError(e) => format!("failed to write pdf file: {}", e),
            }
        )
    }
}
