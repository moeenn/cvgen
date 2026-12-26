use crate::error::Error;
use askama::Template;
use serde::Deserialize;
use std::fs;

#[derive(Deserialize)]
pub struct Contact {
    text: String,
    link: String,
}

#[derive(Deserialize)]
pub struct Skill {
    name: String,
    details: String,
}

#[derive(Deserialize)]
pub struct ExperienceEntry {
    role: String,
    company_name: String,
    location: String,
    start_date: String,
    end_date: String,
    details: Vec<String>,
}

#[derive(Deserialize)]
pub struct EducationEntry {
    school_name: String,
    degree: String,
    year: i32,
}

#[derive(Deserialize, Template)]
#[template(path = "resume.html")]
pub struct ResumeData {
    name: String,
    tagline: String,
    location: String,
    contact: Vec<Contact>,
    summary: String,
    skills: Vec<Skill>,
    experience: Vec<ExperienceEntry>,
    education: Vec<EducationEntry>,
}

impl ResumeData {
    pub fn load(filepath: &String) -> Result<ResumeData, Error> {
        let content = fs::read_to_string(filepath).map_err(|e| Error::FileReadError(e))?;
        let parsed = serde_json::from_str(&content).map_err(|e| Error::JsonLoadError(e))?;
        Ok(parsed)
    }
}
