use super::set_app_data::{set_app_data, SetApp, PrettyName, Args, Image, Target, Wrapper, WrapperArgs};
use std::fmt::Write;

pub fn print_app_info(alias: &str) -> Result<String, (i32, String)> {

    let app: SetApp = set_app_data(alias)?;

    
    //----------------------------------------
    // Format Background
    //----------------------------------------
    let mut background: String = app.background.to_string();

    if app.gui {
        background.push_str(" (overridden by GUI to True)");
    }


    //----------------------------------------
    // Table Formatting
    //----------------------------------------
    let indent:         &str = "    ";
    let label_width:    usize = 14;
    let value_width:    usize = 59;
    let total_width:    usize = label_width + value_width + 5;
    let line:           String = "─".repeat(total_width);
    let header:         &str = "APPLICATION";
    let header_padding: usize = (total_width - header.len()) / 2;

    let mut output:     String = String::new();


    //----------------------------------------
    // Header
    //----------------------------------------
    writeln!(&mut output).unwrap();
    writeln!(&mut output, "{}╭{}╮", indent, line).unwrap();
    writeln!(
        &mut output,
        "{}│{}{}{}│",
        indent,
        " ".repeat(header_padding),
        header,
        " ".repeat(total_width - header_padding - header.len())
    ).unwrap();
    writeln!(&mut output, "{}├{}┤", indent, line).unwrap();


    //----------------------------------------
    // Name
    //----------------------------------------
    writeln!(
        &mut output,
        "{}│ {:<label_width$} │ {:<value_width$} │",
        indent,
        "Name",
        app.name,
        label_width = label_width,
        value_width = value_width
    ).unwrap();


    //----------------------------------------
    // Pretty Name
    //----------------------------------------
    if let PrettyName::Some(pretty_name) = app.pretty_name {
        writeln!(
            &mut output,
            "{}│ {:<label_width$} │ {:<value_width$} │",
            indent,
            "Pretty Name",
            pretty_name,
            label_width = label_width,
            value_width = value_width
        ).unwrap();
    }


    //----------------------------------------
    // Target
    //----------------------------------------
    match app.target {
        Target::None => {}
        Target::Valid(target) => {
            writeln!(
                &mut output,
                "{}│ {:<label_width$} │ {:<value_width$} │",
                indent, "Target", target,
                label_width = label_width,
                value_width = value_width
            ).unwrap();
        }
        Target::Invalid(target) => {
            writeln!(
                &mut output,
                "{}│ {:<label_width$} │ \x1b[31m{:<value_width$}\x1b[0m │",
                indent, "Target", target,
                label_width = label_width,
                value_width = value_width
            ).unwrap();
        }
    }


    //----------------------------------------
    // Args
    //----------------------------------------
    if let Args::Some(args) = app.args {
        for (i, arg) in args.iter().enumerate() {
            writeln!(
                &mut output,
                "{}│ {:<label_width$} │ {:<value_width$} │",
                indent,
                if i == 0 { "Args" } else { "" },
                format!("\"{}\"", arg),
                label_width = label_width,
                value_width = value_width
            ).unwrap();
        }
    }


    //----------------------------------------
    // Background
    //----------------------------------------
    writeln!(
        &mut output,
        "{}│ {:<label_width$} │ {:<value_width$} │",
        indent, "Background", background,
        label_width = label_width,
        value_width = value_width
    ).unwrap();


    //----------------------------------------
    // GUI
    //----------------------------------------
    writeln!(
        &mut output,
        "{}│ {:<label_width$} │ {:<value_width$} │",
        indent, "GUI", app.gui,
        label_width = label_width,
        value_width = value_width
    ).unwrap();


    //----------------------------------------
    // Image
    //----------------------------------------
    if let Image::Some(image) = app.image {
        writeln!(
            &mut output,
            "{}│ {:<label_width$} │ {:<value_width$} │",
            indent, "Image", image,
            label_width = label_width,
            value_width = value_width
        ).unwrap();
    }


    //----------------------------------------
    // Wrapper
    //----------------------------------------
    match app.wrapper {
        Wrapper::None => {}
        Wrapper::Valid(wrapper) => {
            writeln!(
                &mut output,
                "{}│ {:<label_width$} │ {:<value_width$} │",
                indent, "Wrapper", wrapper,
                label_width = label_width,
                value_width = value_width
            ).unwrap();
        }
        Wrapper::Invalid(wrapper) => {
            writeln!(
                &mut output,
                "{}│ {:<label_width$} │ \x1b[31m{:<value_width$}\x1b[0m │",
                indent, "Wrapper", wrapper,
                label_width = label_width,
                value_width = value_width
            ).unwrap();
        }
    }


    //----------------------------------------
    // Wrapper Args
    //----------------------------------------
    if let WrapperArgs::Some(wrapper_args) = app.wrapper_args {
        for (i, wrapper_arg) in wrapper_args.iter().enumerate() {
            writeln!(
                &mut output,
                "{}│ {:<label_width$} │ {:<value_width$} │",
                indent,
                if i == 0 { "Wrapper Args" } else { "" },
                format!("\"{}\"", wrapper_arg),
                label_width = label_width,
                value_width = value_width
            ).unwrap();
        }
    }


    //----------------------------------------
    // Valid
    //----------------------------------------
    writeln!(
        &mut output,
        "{}│ {:<label_width$} │ {:<value_width$} │",
        indent, "Valid", app.valid,
        label_width = label_width,
        value_width = value_width
    ).unwrap();


    //----------------------------------------
    // Footer
    //----------------------------------------
    writeln!(&mut output, "{}╰{}╯", indent, line).unwrap();
    writeln!(&mut output).unwrap();

    Ok(output)
}
