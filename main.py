#! /bin/env python3

import json
import os

from jinja2 import Environment, FileSystemLoader, StrictUndefined, select_autoescape
from pydantic import BaseModel
from weasyprint import CSS, HTML


class Contact(BaseModel):
    text: str
    link: str


class Skill(BaseModel):
    name: str
    details: str


class WorkHistoryEntry(BaseModel):
    role: str
    company_name: str
    location: str
    start_date: str
    end_date: str
    details: list[str]


class EducationEntry(BaseModel):
    school_name: str
    degree: str
    year: int


class ResumeData(BaseModel):
    name: str
    tagline: str
    contact: list[Contact]
    summary: str
    skills: list[Skill]
    work_history: list[WorkHistoryEntry]
    education: list[EducationEntry]


def load_data() -> ResumeData:
    input_file = "resume.json"
    if not os.path.exists(input_file):
        raise FileNotFoundError(f"{input_file} not found")

    with open("resume.json", "rt") as file:
        raw = json.load(file)
        return ResumeData(**raw)


def main() -> None:
    data = load_data()
    print("[INFO] resume.json read and parsed")

    env = Environment(
        loader=FileSystemLoader("templates"),
        autoescape=select_autoescape(["html"]),
        undefined=StrictUndefined,
        trim_blocks=True,
        lstrip_blocks=True,
    )

    template = env.get_template("resume.html")
    html = template.render(data=data)
    print("[INFO] html rendered")

    out_path = "resume.pdf"
    if os.path.exists(out_path):
        print("[INFO] old resume.pdf removed")
        os.remove(out_path)

    HTML(string=html).write_pdf(
        out_path,
        stylesheets=[
            CSS(filename="public/style.css"),
            CSS(string="@page { @bottom-right { content: none; } }"),
        ],
    )
    print("[INFO] pdf written to disk")


if __name__ == "__main__":
    try:
        main()
    except KeyboardInterrupt:
        print("ctrl+c: exiting...")
