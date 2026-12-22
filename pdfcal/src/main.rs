/*
 * Copyright 2024 Miklos Vajna
 *
 * SPDX-License-Identifier: MIT
 */

#![deny(warnings)]
#![warn(clippy::all)]
#![warn(missing_docs)]

//! Commandline interface to pdfcal.

use anyhow::Context as _;
use pdfium_render::prelude::PdfColor;
use pdfium_render::prelude::PdfDocument;
use pdfium_render::prelude::PdfMatrix;
use pdfium_render::prelude::PdfPage;
use pdfium_render::prelude::PdfPageImageObject;
use pdfium_render::prelude::PdfPageObjectCommon as _;
use pdfium_render::prelude::PdfPageObjectsCommon as _;
use pdfium_render::prelude::PdfPagePaperSize;
use pdfium_render::prelude::PdfPoints;
use pdfium_render::prelude::Pdfium;
use std::ffi::OsStr;
use std::io::Write as _;

/// Invokes the given external program with the given arguments, failing on a non-zero exit code.
fn run(debug: bool, program: &str, args: &[&OsStr]) -> anyhow::Result<()> {
    if debug {
        let args_joined = args
            .iter()
            .map(|a| a.to_string_lossy())
            .collect::<Vec<_>>()
            .join(" ");
        print!("{program} {args_joined}...");
        std::io::stdout().flush()?;
    }
    let exit_status = std::process::Command::new(program).args(args).status()?;
    let exit_code = exit_status.code().context("code() failed")?;
    if exit_code != 0 {
        return Err(anyhow::anyhow!("{program} failed"));
    }
    if debug {
        println!("done");
    }

    Ok(())
}

struct Arguments {
    debug: bool,
    limit: Option<u16>,
    output: String,
    year: i32,
    a4: bool,
}

impl Arguments {
    fn parse(argv: &[String]) -> anyhow::Result<Self> {
        let debug_arg = clap::Arg::new("debug")
            .short('d')
            .long("debug")
            .action(clap::ArgAction::SetTrue)
            .help("Add debug output to the PDF, disabled by default");
        let a4_arg = clap::Arg::new("a4")
            .short('a')
            .long("a4")
            .action(clap::ArgAction::SetTrue)
            .help("Use A4 (and not A5) as size for one month, disabled by default");
        let limit_arg = clap::Arg::new("limit")
            .short('l')
            .long("limit")
            .value_parser(clap::value_parser!(u16).range(1..=12))
            .required(false)
            .help("Limit the output to the first <limit> months, disabled by default");
        let output_arg = clap::Arg::new("output")
            .short('o')
            .long("output")
            .value_parser(clap::value_parser!(String))
            .default_value("out.pdf")
            .help("Output PDF file path (default: out.pdf)");
        let default_year = time::OffsetDateTime::now_utc().year() + 1;
        let year_arg = clap::Arg::new("year")
            .short('y')
            .long("year")
            .value_parser(clap::value_parser!(i32))
            .help("Year to generate calendars for (default: next year)");
        let args = [debug_arg, limit_arg, a4_arg, output_arg, year_arg];
        let app = clap::Command::new("pdfcal");
        let matches = app.args(&args).try_get_matches_from(argv)?;
        let debug = *matches.get_one::<bool>("debug").context("no debug arg")?;
        let limit = matches.get_one::<u16>("limit").cloned();
        let output = matches
            .get_one::<String>("output")
            .context("no output arg")?
            .clone();
        let year = matches
            .get_one::<i32>("year")
            .copied()
            .unwrap_or(default_year);
        let a4 = *matches.get_one::<bool>("a4").context("no a4 arg")?;
        Ok(Arguments {
            debug,
            limit,
            output,
            year,
            a4,
        })
    }
}

fn create_grid(args: &Arguments, page: &mut PdfPage) -> anyhow::Result<()> {
    if args.debug {
        let a4_size = PdfPagePaperSize::a4();
        if !args.a4 {
            page.objects_mut().create_path_object_line(
                a4_size.width() / 2.0,
                PdfPoints::new(0.0),
                a4_size.width() / 2.0,
                a4_size.height(),
                PdfColor::new(255, 0, 0, 255),
                PdfPoints::new(3.0),
            )?;
        }
        page.objects_mut().create_path_object_line(
            PdfPoints::new(0.0),
            a4_size.height() / 2.0,
            a4_size.width(),
            a4_size.height() / 2.0,
            PdfColor::new(255, 0, 0, 255),
            PdfPoints::new(3.0),
        )?;
    }

    Ok(())
}

fn make_month_calendar<'a>(
    args: &Arguments,
    pdfium: &'a Pdfium,
    document: &mut PdfDocument<'a>,
    page: &mut PdfPage<'a>,
    matrix: Option<PdfMatrix>,
    month: &str,
) -> anyhow::Result<()> {
    let year_str = args.year.to_string();
    let locale = sys_locale::get_locales()
        .find(|i| !i.starts_with("C") && !i.starts_with("POSIX"))
        .context("no locale")?;
    let lang = locale
        .split(['-', '_'])
        .next()
        .context("split() failed")?
        .to_lowercase();
    let cal_ps = tempfile::Builder::new().suffix(".ps").tempfile()?;
    let config = format!("calendar_{lang}.txt");
    run(
        args.debug,
        "pcal",
        &[
            OsStr::new("-o"),
            cal_ps.path().as_os_str(),
            OsStr::new("-f"),
            OsStr::new(&config),
            OsStr::new(month),
            OsStr::new(&year_str),
        ],
    )?;
    let cal_pdf = tempfile::Builder::new().suffix(".pdf").tempfile()?;
    run(
        args.debug,
        "ps2pdf",
        &[cal_ps.path().as_os_str(), cal_pdf.path().as_os_str()],
    )?;
    let cal_doc = pdfium.load_pdf_from_file(cal_pdf.path(), None)?;
    let cal_pages = cal_doc.pages();
    let mut cal_page = cal_pages.get(0)?;
    let mut cal_object = cal_page
        .objects_mut()
        .copy_into_x_object_form_object(document)?;
    cal_object.move_to_page(page)?;

    if let Some(matrix) = matrix {
        cal_object.apply_matrix(matrix)?;
    } else {
        let a4_size = PdfPagePaperSize::a4();
        let a4_to_a5 = a4_size.width().value / a4_size.height().value;
        cal_object.scale(a4_to_a5, a4_to_a5)?;
    }

    Ok(())
}

fn make_month_image<'a>(
    args: &Arguments,
    document: &PdfDocument<'a>,
    page: &mut PdfPage<'a>,
    matrix: Option<PdfMatrix>,
    month: &str,
) -> anyhow::Result<()> {
    if args.debug {
        print!("making the image part...");
        std::io::stdout().flush()?;
    }
    let image_path = format!("images/{month}.jpg");
    // The JPEG is added to the PDF as-is, pdfium only wraps it in a stream
    // object, so it is not decoded and re-compressed at all.
    let image_object = PdfPageImageObject::new_from_jpeg_file(document, &image_path)
        .context(format!("failed to load {image_path}"))?;
    let a4_size = PdfPagePaperSize::a4();

    if let Some(matrix) = matrix {
        let mut image_object = image_object;
        let landscape_size = a4_size.landscape();
        // Larger top margin for the binding, no bottom margin since the calendar has one already.
        let margin_side = PdfPoints::from_mm(20.0);
        let margin_top = PdfPoints::from_mm(30.0);
        let image_bb_width = landscape_size.width() - margin_side * 2.0;
        let image_bb_height = landscape_size.height() - margin_top;
        let pixel_ratio = image_object.width()? as f32 / image_object.height()? as f32;
        let image_width = PdfPoints::new(
            image_bb_width
                .value
                .min(image_bb_height.value * pixel_ratio),
        );
        let image_height = image_width / pixel_ratio;
        image_object.scale(image_width.value, image_height.value)?;
        image_object.translate(
            margin_side + (image_bb_width - image_width) / 2.0,
            PdfPoints::new(0.0),
        )?;
        let mut image_object = page.objects_mut().add_image_object(image_object)?;
        image_object.apply_matrix(matrix)?;
    } else {
        // Top/right/bottom margin, no left (that is provided by pcal).
        // For a4, no bottom.
        let margin = PdfPoints::from_mm(15.0);
        let image_bb_width = a4_size.width() - margin * 2.0;
        let image_bb_height = a4_size.height() / 2.0 - margin;
        let pixel_ratio = image_object.width()? as f32 / image_object.height()? as f32;
        let image_width = PdfPoints::new(
            image_bb_width
                .value
                .min(image_bb_height.value * pixel_ratio),
        );
        let image_height = image_width / pixel_ratio;
        let mut image_object = page.objects_mut().add_image_object(image_object)?;
        image_object.scale(image_width.value, image_height.value)?;
        image_object.translate(
            margin + (image_bb_width - image_width) / 2.0,
            a4_size.height() / 2.0 + (image_bb_height - image_height) / 2.0,
        )?;
    }
    if args.debug {
        println!("done");
    }

    Ok(())
}

fn main() -> anyhow::Result<()> {
    let argv: Vec<String> = std::env::args().collect();
    let args = Arguments::parse(&argv)?;
    let pdfium = Pdfium::default();

    let a4_size = PdfPagePaperSize::a4();
    let mut output_pdf = pdfium.create_new_pdf()?;
    let mut page = output_pdf.pages_mut().create_page_at_end(a4_size)?;
    create_grid(&args, &mut page)?;

    for month in 1..13 {
        println!("{month}...");
        let month_string = format!("{month:02}");

        // Portrait A4 page: upper half contains first calendar and the first image,
        // lower half contains the second calendar and the second image.
        let odd = month % 2 == 1;
        if (odd || args.a4) && month > 1 {
            page = output_pdf.pages_mut().create_page_at_end(a4_size)?;
            create_grid(&args, &mut page)?;
        }

        let (calendar_matrix, image_matrix) = if args.a4 {
            (None, None)
        } else {
            let offset_y = if odd {
                a4_size.height()
            } else {
                a4_size.height() / 2.0
            };
            let calendar_matrix = PdfMatrix::IDENTITY
                .rotate_clockwise_degrees(90.0)?
                .scale(0.5, 0.5)?
                .translate(PdfPoints::new(0.0), offset_y)?;
            let image_matrix =
                calendar_matrix.translate(a4_size.width() / 2.0, PdfPoints::new(0.0))?;
            (Some(calendar_matrix), Some(image_matrix))
        };

        // Handle the calendar part.
        make_month_calendar(
            &args,
            &pdfium,
            &mut output_pdf,
            &mut page,
            calendar_matrix,
            &month_string,
        )?;

        // Handle the image part.
        make_month_image(&args, &output_pdf, &mut page, image_matrix, &month_string)?;

        if let Some(limit) = args.limit
            && month == limit
        {
            break;
        }
    }

    Ok(output_pdf.save_to_file(&args.output)?)
}
